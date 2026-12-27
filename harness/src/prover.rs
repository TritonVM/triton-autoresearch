//! Proving in a separate process, after neptune-core's `ProverJob` and its
//! binary `neptune-prover`.
//!
//! A [`ProverJob`] is a complete description of one proving: the program,
//! the claim and the nondeterminism. [`prove_out_of_process`] starts the
//! harness binary again with the hidden command `prove`, and writes the job
//! as JSON to its standard input. That process, [`prove_job_from_stdin`],
//! runs the program, proves the claim, and writes a [`ProverOutput`] as JSON
//! to its standard output: the proof, together with the time and the peak
//! memory of the proving. It does nothing else, so that its peak resident
//! set size is that of the proving, as section *Metrics* defines peak
//! memory. Reading the job counts toward the peak: at `triton-vm` commit
//! `adde141a`, the job of the workload had 16 MB, and the peaks were 57 GB
//! with caching and 15 GB without.
//!
//! Every proving of the harness runs this way, so the process that runs
//! `measure` holds no more than its programs and proofs. That matters for
//! peak memory: on Linux, `ru_maxrss` of a child process starts at the peak
//! of its parent at the time of `fork`, and `execve` keeps that value. A
//! parent that proved in its own process would pass a peak of tens of GB to
//! every child, and both prover paths would report that same value. The
//! prover process checks that its `ru_maxrss` agrees with `VmHWM`, the peak
//! of its own address space since `execve`.
//!
//! # Profiles
//!
//! triton-vm's default feature `no_profile` compiles the prover profiler out.
//! The timed runs use the harness binary itself, which has the harness's
//! default feature `no_profile` and thus measures the build that users of
//! triton-vm get (`AUTORESEARCH.md`, section *Measurement Procedure*, item
//! 2). The prover profiles come from a second build of the harness binary,
//! without that feature ([`build_profiling_binary`]).

use std::fs;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;
use std::time::Instant;

use serde::Deserialize;
use serde::Serialize;
use tasm_lib::triton_vm::prelude::*;
use tasm_lib::triton_vm::profiler;

use crate::programs::ProvenClaim;
use crate::programs::SecretWitness;
use crate::table::TABLES;

/// The randomness seed of every proof that the harness generates. With a
/// fixed seed, a proof is a function of the code, the program and its input
/// alone; section *Metrics*, paragraph *The pair*, explains why that matters.
pub const SEED: [u8; 32] = [0; 32];

/// One proving, as the prover process reads it from standard input.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProverJob {
    pub program: Program,
    pub claim: Claim,
    pub nondeterminism: NonDeterminism,
}

/// What the prover process writes to standard output.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProverOutput {
    pub proof: Proof,
    /// The heights of the nine tables of the execution trace, in the order of
    /// [`TABLES`].
    pub table_heights: [usize; 9],
    /// Wall-clock time of `VM::trace_execution` plus `Prover::prove`, in
    /// seconds.
    pub seconds: f64,
    /// `ru_maxrss` of the prover process, in bytes.
    pub peak_rss_bytes: u64,
    /// The number of threads of Rayon's global thread pool.
    pub rayon_threads: usize,
}

impl<W: SecretWitness> From<&W> for ProverJob {
    fn from(witness: &W) -> Self {
        Self {
            program: witness.program(),
            claim: witness.claim(),
            nondeterminism: witness.nondeterminism(),
        }
    }
}

impl ProverJob {
    /// Run the program and prove the claim in this process, with the default
    /// STARK parameters and randomness seed [`SEED`]. Returns the proof and
    /// the heights of the nine tables of the execution trace, in the order of
    /// [`TABLES`]. Panics if the program crashes or its output differs from
    /// the claim's.
    pub fn prove(&self) -> (Proof, [usize; 9]) {
        let input = self.claim.input.clone().into();
        let (aet, output) =
            VM::trace_execution(self.program.clone(), input, self.nondeterminism.clone()).unwrap();
        assert_eq!(
            output, self.claim.output,
            "the program's output differs from the claim"
        );
        let table_heights = TABLES.map(|(table, _)| aet.height_of_table(table));
        let proof = Prover::new(Stark::default())
            .set_randomness_seed_which_may_break_zero_knowledge(SEED)
            .prove(&self.claim, &aet)
            .unwrap();
        (proof, table_heights)
    }

    /// Prove this job in a separate process, by running `binary prove`, and
    /// return the job's claim with the proof. `binary` is a build of the
    /// harness. Panics if the prover process fails.
    pub fn prove_out_of_process(&self, binary: &Path) -> ProvenClaim {
        let output = prove_out_of_process(binary, self, &[], None);
        ProvenClaim {
            claim: self.claim.clone(),
            proof: output.proof,
        }
    }
}

/// Prove `job` in a separate process and return what that process reports:
/// the proof, the time, the peak memory and the number of Rayon threads.
///
/// The process is `binary prove`, where `binary` is a build of the harness,
/// with the environment variables `env` added; `measure` uses `env` to set
/// `TVM_LDE_TRACE`. With `profile`, the process also writes triton-vm's
/// prover profile to that path, which requires the binary of
/// [`build_profiling_binary`]. Panics if the process fails.
pub fn prove_out_of_process(
    binary: &Path,
    job: &ProverJob,
    env: &[(&str, &str)],
    profile: Option<&Path>,
) -> ProverOutput {
    eprintln!("running `{} prove` with {env:?}", binary.display());
    let mut child = Command::new(binary)
        .arg("prove")
        .args(
            profile
                .map(|path| [Path::new("--profile"), path])
                .into_iter()
                .flatten(),
        )
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();

    // Writing the whole job before reading the output cannot deadlock: the
    // prover reads all of its input before it writes anything.
    let mut stdin = child.stdin.take().unwrap();
    serde_json::to_writer(&mut stdin, job).unwrap();
    stdin.flush().unwrap();
    drop(stdin);

    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "the prover failed: {}",
        output.status
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

/// The prover process: the hidden command `prove`. Reads a JSON
/// [`ProverJob`] from standard input, proves it, and writes a JSON
/// [`ProverOutput`] to standard output. With `profile`, also records
/// triton-vm's prover profile and writes it there.
pub fn prove_job_from_stdin(profile: Option<&Path>) {
    assert!(
        profile.is_none() || !cfg!(feature = "no_profile"),
        "this binary has the prover profiler compiled out; see `build_profiling_binary`"
    );
    let job: ProverJob = serde_json::from_reader(std::io::stdin().lock()).unwrap();

    // The fixed tuple of the PLONK proof is a constant of the two-to-one
    // verifier: its commitment is computed once, before the timed proving,
    // and stays in memory, where the peak counts it.
    #[cfg(feature = "precommit-fixed")]
    if !job.claim.obligations.is_empty() {
        // the circuits of the pair whose root the claim's obligation of `P` has
        let plonk = crate::programs::plonk();
        let root = job.claim.obligations.last().unwrap().root;
        let i = plonk
            .snippet
            .roots
            .iter()
            .position(|&(_, r)| r == root)
            .unwrap();
        let circuit = &plonk.circuits[i].1;
        let witness =
            tasm_lib::verifier::plonk::prover::fixed_witness(&plonk.snippet, [circuit, circuit]);
        assert!(witness.precommit());
    }

    if profile.is_some() {
        profiler::start("proving");
    }
    let start = Instant::now();
    let (proof, table_heights) = job.prove();
    let seconds = start.elapsed().as_secs_f64();
    if let Some(path) = profile {
        fs::write(path, profiler::finish().to_string()).unwrap();
    }

    let output = ProverOutput {
        proof,
        table_heights,
        seconds,
        peak_rss_bytes: peak_rss_bytes(),
        rayon_threads: rayon::current_num_threads(),
    };
    serde_json::to_writer(std::io::stdout().lock(), &output).unwrap();
}

/// The peak resident set size of this process in bytes: `ru_maxrss` of
/// `getrusage`, which Linux reports in kibibytes.
///
/// Panics if `ru_maxrss` differs from `VmHWM` of `/proc/self/status`, the
/// peak of this process's own address space, by more than the larger of two
/// tolerances. A larger difference means that `ru_maxrss` includes the
/// parent's peak; see the [module documentation](self). A smaller difference
/// is expected: the kernel counts resident pages in per-CPU counters,
/// `getrusage` reads their approximate total, and `/proc/self/status` their
/// exact sum. Each CPU's counter holds back fewer than `max(32, 2·c)` pages,
/// where `c` is the number of online CPUs, so the approximation is off by
/// fewer than `c·max(32, 2·c)` pages: 4.5 MiB with 24 CPUs and pages of
/// 4 KiB. The first tolerance is this bound. The second is 0.1 % of the peak,
/// a tenth of the noise margin for memory. On the first machine measured, the
/// difference was 3 MB at a peak of 57 GB, and 3 MB at a peak of 345 MB.
fn peak_rss_bytes() -> u64 {
    // SAFETY: `getrusage` writes a `rusage` struct, for which all-zero bytes
    // are a valid value, and reads nothing.
    let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
    let status = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut usage) };
    assert_eq!(status, 0, "getrusage failed");
    let max_rss_kibibytes = u64::try_from(usage.ru_maxrss).unwrap();

    let status = fs::read_to_string("/proc/self/status").unwrap();
    let hwm_kibibytes: u64 = status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|value| value.trim().trim_end_matches(" kB").parse().ok())
        .expect("VmHWM in /proc/self/status");
    // SAFETY: `sysconf` reads nothing and writes nothing.
    let (num_cpus, page_bytes) = unsafe {
        (
            libc::sysconf(libc::_SC_NPROCESSORS_ONLN),
            libc::sysconf(libc::_SC_PAGESIZE),
        )
    };
    let num_cpus = u64::try_from(num_cpus).expect("number of online CPUs");
    let page_kibibytes = u64::try_from(page_bytes).expect("page size") / 1024;
    let counter_kibibytes = num_cpus * 32.max(2 * num_cpus) * page_kibibytes;
    let tolerance_kibibytes = counter_kibibytes.max(hwm_kibibytes / 1000);

    let difference = max_rss_kibibytes.abs_diff(hwm_kibibytes);
    assert!(
        difference <= tolerance_kibibytes,
        "ru_maxrss ({max_rss_kibibytes} KiB) differs from VmHWM ({hwm_kibibytes} KiB) \
         by more than {tolerance_kibibytes} KiB"
    );

    1024 * max_rss_kibibytes
}

/// Build the harness binary without its default feature `no_profile`, so
/// that triton-vm's prover profiler is compiled in, into
/// `target/profiling/`, and return its path. The build uses the same
/// toolchain, profile, `RUSTFLAGS` and features `proof-hints` and
/// `plonk-air` as this binary.
pub fn build_profiling_binary() -> PathBuf {
    eprintln!("building the harness with the prover profiler");
    let manifest_directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    let target = manifest_directory.join("target").join("profiling");
    let status = Command::new("cargo")
        .args([
            "build",
            "--release",
            "--no-default-features",
            "--target-dir",
        ])
        .arg(&target)
        // The profiling binary verifies with the same interface as this one.
        .args(if cfg!(feature = "plonk-air") {
            vec!["--features", "plonk-air"]
        } else if cfg!(feature = "proof-hints") {
            vec!["--features", "proof-hints"]
        } else {
            vec![]
        })
        .current_dir(manifest_directory)
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "building the profiling binary failed");
    target.join("release").join("harness")
}
