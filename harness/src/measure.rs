//! The command `measure`: one measurement of the checked-out code.
//!
//! # Steps
//!
//! `measure` does no proving in its own process: every proving is a
//! [`ProverJob`] for a prover process (module [`crate::prover`]).
//!
//! 1. Build the harness binary a second time, with triton-vm's prover
//!    profiler compiled in ([`prover::build_profiling_binary`]). The timed
//!    runs use the running binary itself.
//! 2. Compute the base input `n` ([`BaseWitness::base_input`]) and the two
//!    recursion chains ([`recursion_chain`]) from `n` and from `n - 1`. The
//!    chains fix `j`, the smallest index at which both have reached their
//!    fixed point, and the pairs `chain[j]` and `chain'[j]` that the workload
//!    reads. The base input, `j` and the padded heights of the chains go to
//!    standard error, where they help a reader of the log but are not
//!    recorded.
//! 3. Run the single verifier on `chain[j]` for the VM profile. Nothing of
//!    this run is recorded in the table.
//! 4. Prove the workload, the two-to-one verifier on `chain[j]` and
//!    `chain'[j]`, with `TVM_LDE_TRACE=cache`, for `time_caching` and
//!    `memory_caching`, and with `TVM_LDE_TRACE=no_cache`, for `time_frugal`
//!    and `memory_frugal`. The prover process also reports the nine table
//!    heights of the workload's execution trace, the largest of which is
//!    `max_row_count`. The size of its proof is `proof_size`.
//! 5. Prove the workload on each prover path once more with the profiling
//!    build, untimed, for the prover profiles.
//! 6. Append the [`Measurement`] as a row to the table of the machine (module
//!    [`crate::table`]), and write the three profiles to `profiles/`.
//!
//! # Profiles
//!
//! Each measurement writes three files to the directory `profiles/` of this
//! repository, named after the number `<row>` of its row in the table of the
//! machine. Git ignores the directory, so the profiles are never committed.
//!
//! - `<row>-vm.md`: the VM profile of the single verifier on `chain[j]`, from
//!   `VM::profile`. It has one line for every TASM procedure at every call
//!   depth, with the number of clock cycles (rows of the Processor table) that
//!   its calls take, and the rows they add to the OpStack, Ram, Hash and U32
//!   tables, each also as a share of the total.
//! - `<row>-prover-caching.txt` and `<row>-prover-frugal.txt`: the profile of
//!   triton-vm's prover on the workload, on either prover path, from
//!   `triton_vm::profiler`. It lists the prover's routines as a tree, with the
//!   time that each takes.
//!
//! triton-vm's default feature `no_profile` compiles the prover profiler out,
//! and the timed runs measure that default build, which users of the crate
//! get. The prover profiles therefore come from the second build, in two
//! extra runs whose time and memory are not recorded.

use std::fs;
use std::path::Path;

use serde::Deserialize;
use serde::Serialize;
use tasm_lib::triton_vm::prelude::*;

use crate::machine;
use crate::machine::Commits;
use crate::programs::BASE_PADDED_HEIGHT;
use crate::programs::BaseWitness;
use crate::programs::ProvenClaim;
use crate::programs::SecretWitness;
use crate::programs::SingleVerifierWitness;
use crate::programs::TwoToOneVerifierWitness;
use crate::prover;
use crate::prover::ProverJob;
use crate::table;

/// The number of proofs at which [`recursion_chain`] panics if the padded
/// height is still changing. Section *Metrics* expects `j` to be 1 or 2, so
/// the chain to have 3 or 4 proofs.
const MAX_CHAIN_LENGTH: usize = 10;

/// One measurement: one row of the table of the machine it was taken on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    /// Date and time of the measurement, `YYYY-MM-DD HH:MM`.
    pub date: String,
    pub commits: Commits,
    pub metrics: Metrics,
    /// The heights of the nine tables in the execution trace of the workload,
    /// the two-to-one verifier on two copies of `chain[j]`, in the order of
    /// [`TABLES`](crate::table::TABLES).
    pub table_heights: [usize; 9],
}

/// The six metrics of section *Metrics*.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Metrics {
    /// Prover time on the caching path, in seconds.
    pub time_caching: f64,
    /// Peak memory on the caching path, in GB (10^9 bytes).
    pub memory_caching: f64,
    /// Prover time on the frugal path, in seconds.
    pub time_frugal: f64,
    /// Peak memory on the frugal path, in GB (10^9 bytes).
    pub memory_frugal: f64,
    /// The size of the encoded proof of the workload, `chain[j + 1]`, in
    /// bytes.
    pub proof_size: usize,
    /// The largest of the nine table heights of the workload.
    pub max_row_count: usize,
}

/// Measure the checked-out commits of `triton-vm`, `tasm-lib` and
/// `twenty-first` on this machine, and append the result as a row to the
/// table of the machine `alias`, `measurements/<alias>.md`. Also write the
/// VM profile and the two prover profiles to `profiles/`, named after the
/// row's number.
///
/// The [module documentation](self) lists the steps in order.
///
/// Fails, and appends nothing, if `measurements/<alias>.md` exists and holds
/// a machine record that differs from this machine's, or if a repository
/// changed its commit or tracked files while the command ran. Panics if a prover
/// process fails, or if the four provings of the workload do not all produce
/// the same proof.
pub fn measure(alias: &str) -> Result<(), String> {
    // The commits are read before anything is built or run, and again at the
    // end: a checkout during the measurement would otherwise label the row
    // with code that was not measured.
    let commits = machine::commits();
    let prover = std::env::current_exe().unwrap();
    let profiling_prover = prover::build_profiling_binary();

    eprintln!("computing the base input");
    let base = BaseWitness::base_input();
    let other_base = BaseWitness { n: base.n - 1 };
    assert_eq!(other_base.padded_height(), BASE_PADDED_HEIGHT);
    let mut chain = recursion_chain(&base, &prover);
    let mut other_chain = recursion_chain(&other_base, &prover);
    let j = chain.len().max(other_chain.len()) - 2;
    extend_chain(&mut chain, j, &prover);
    extend_chain(&mut other_chain, j, &prover);
    let heights = |chain: &[ProvenClaim]| -> Vec<usize> {
        chain
            .iter()
            .map(|p| p.proof.padded_height().unwrap())
            .collect()
    };
    eprintln!(
        "base input {}, j = {j}, padded heights of the chains {:?} and {:?}",
        base.n,
        heights(&chain),
        heights(&other_chain),
    );

    let pair = &chain[j];
    let single_verifier = SingleVerifierWitness {
        proof: pair.proof.clone(),
        claim: pair.claim.clone(),
    };
    eprintln!("profiling the single verifier on chain[{j}]");
    let (_, vm_profile) = VM::profile(
        single_verifier.program(),
        single_verifier.standard_input(),
        single_verifier.nondeterminism(),
    )
    .unwrap();

    let workload = ProverJob::from(&TwoToOneVerifierWitness::pair(pair, &other_chain[j]));
    let caching = [("TVM_LDE_TRACE", "cache")];
    let frugal = [("TVM_LDE_TRACE", "no_cache")];
    let caching_run = prover::prove_out_of_process(&prover, &workload, &caching, None);
    let frugal_run = prover::prove_out_of_process(&prover, &workload, &frugal, None);
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    let caching_profile = target.join("prover-caching.txt");
    let frugal_profile = target.join("prover-frugal.txt");
    let profiled_runs = [
        prover::prove_out_of_process(
            &profiling_prover,
            &workload,
            &caching,
            Some(&caching_profile),
        ),
        prover::prove_out_of_process(&profiling_prover, &workload, &frugal, Some(&frugal_profile)),
    ];

    let workload_proof = &caching_run.proof;
    for run in [&caching_run, &frugal_run]
        .into_iter()
        .chain(&profiled_runs)
    {
        assert_eq!(&run.proof, workload_proof, "proving is not deterministic");
        assert_eq!(run.table_heights, caching_run.table_heights);
    }
    let table_heights = caching_run.table_heights;
    assert_eq!(
        padded_height(&table_heights),
        workload_proof.padded_height().unwrap(),
        "the padded height derived from the table heights differs from the proof's"
    );
    assert_eq!(caching_run.rayon_threads, frugal_run.rayon_threads);

    let measurement = Measurement {
        date: machine::command_output("date", &["+%F %H:%M"]),
        commits: commits.clone(),
        metrics: Metrics {
            time_caching: caching_run.seconds,
            memory_caching: caching_run.peak_rss_bytes as f64 / 1e9,
            time_frugal: frugal_run.seconds,
            memory_frugal: frugal_run.peak_rss_bytes as f64 / 1e9,
            proof_size: 8 * workload_proof.0.len(),
            max_row_count: *table_heights.iter().max().unwrap(),
        },
        table_heights,
    };
    if machine::commits() != commits {
        return Err(
            "a repository changed its checked-out commit or tracked files during the \
             measurement; measure again"
                .into(),
        );
    }
    let machine = machine::this_machine(alias, caching_run.rayon_threads);
    let number = table::append(&machine, &measurement)?;
    print!(
        "{}{}",
        table::column_header(),
        table::format_row(number, &measurement)
    );
    eprintln!(
        "appended as row {number} to {}",
        table::path(alias).display()
    );

    let profiles = machine::repository_root().join("profiles");
    fs::create_dir_all(&profiles).unwrap();
    let profile_path = |name| profiles.join(format!("{number}-{name}"));
    fs::write(profile_path("vm.md"), vm_profile.to_string()).unwrap();
    fs::rename(caching_profile, profile_path("prover-caching.txt")).unwrap();
    fs::rename(frugal_profile, profile_path("prover-frugal.txt")).unwrap();
    eprintln!("wrote the profiles to {}", profiles.display());
    Ok(())
}

/// Prove the base program, then prove the verification of that proof, and so
/// on, until the padded height stops changing. Returns every proof with its
/// claim, in order. Section *Metrics*, paragraph *The input*, defines this
/// sequence.
///
/// - The first proof, `chain[0]`, proves that the base program ran on the
///   base input.
/// - Each further proof, `chain[i + 1]`, proves that the two-to-one verifier
///   accepted two copies of the previous proof, `chain[i]`.
///
/// The function stops after the first proof whose padded height equals that
/// of the proof before it. With `j` as the index of that earlier proof, the
/// returned list ends with `chain[j]` and `chain[j + 1]`. `chain[j]` is the
/// input of the workload, and `chain[j + 1]` is the proof that the workload
/// produces.
///
/// Every proof is made in a prover process (module [`crate::prover`]).
/// Panics if the list reaches [`MAX_CHAIN_LENGTH`] proofs and the padded
/// height is still changing.
fn recursion_chain(base: &BaseWitness, prover: &Path) -> Vec<ProvenClaim> {
    eprintln!("proving chain[0]");
    let mut chain = vec![ProverJob::from(base).prove_out_of_process(prover)];
    loop {
        let previous = chain.last().unwrap();
        eprintln!("proving chain[{}]", chain.len());
        let job = ProverJob::from(&TwoToOneVerifierWitness::twice(previous));
        let next = job.prove_out_of_process(prover);

        let settled =
            next.proof.padded_height().unwrap() == previous.proof.padded_height().unwrap();
        chain.push(next);
        if settled {
            return chain;
        }
        assert!(
            chain.len() < MAX_CHAIN_LENGTH,
            "the padded heights do not settle"
        );
    }
}

/// Extend `chain`, which [`recursion_chain`] returned, until it holds
/// `chain[j]` and `chain[j + 1]`. A chain that has reached its fixed point keeps
/// its padded height, which the function checks.
fn extend_chain(chain: &mut Vec<ProvenClaim>, j: usize, prover: &Path) {
    while chain.len() < j + 2 {
        let previous = chain.last().unwrap();
        eprintln!("extending a chain to index {}", chain.len());
        let next =
            ProverJob::from(&TwoToOneVerifierWitness::twice(previous)).prove_out_of_process(prover);
        assert_eq!(
            next.proof.padded_height().unwrap(),
            previous.proof.padded_height().unwrap(),
            "a padded height changed after the fixed point"
        );
        chain.push(next);
    }
}

/// The padded height of an execution trace with the nine table heights
/// `table_heights`: the largest of them rounded up to a power of two, as
/// triton-vm's `AlgebraicExecutionTrace::padded_height` computes it.
pub fn padded_height(table_heights: &[usize; 9]) -> usize {
    table_heights.iter().max().unwrap().next_power_of_two()
}
