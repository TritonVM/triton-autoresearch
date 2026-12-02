//! How long it takes to prove a four-in, four-out `ProofCollection`
//! transaction of neptune-core, and how much memory that takes.
//!
//! This benchmark is optional and informational. No rule of `AUTORESEARCH.md`
//! reads it, and it does not decide whether a change improves performance:
//! section 2 of `AUTORESEARCH.md` alone decides that.
//!
//! A `ProofCollection` holds one proof for each of the programs
//! `RemovalRecordsIntegrity`, `CollectLockScripts`, `KernelToOutputs` and
//! `CollectTypeScripts`, one for each distinct lock script and one for each
//! distinct type script. [`jobs`] derives these provings from a primitive
//! witness as `ProofCollection::produce` does. Every proving runs in the
//! harness's prover process (`harness prove`, see the harness's module
//! `prover`), once with `TVM_LDE_TRACE=cache` and once with
//! `TVM_LDE_TRACE=no_cache`. The benchmark prints, per prover path, the time
//! and peak memory of every proving, their total time and their largest
//! peak. neptune-core proves the collection one proof after the other, so
//! these are the time and the peak memory of producing it.
//!
//! The claims carry the proof version that `Claim::new` gives, not the one of
//! a consensus rule set. The version enters the Fiat-Shamir transcript only,
//! so it changes neither time nor memory.
//!
//! ```sh
//! cargo run --release
//! ```

use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Stdio;

use neptune_consensus::proof_abstractions::SecretWitness;
use neptune_consensus::transaction::primitive_witness::PrimitiveWitness;
use neptune_consensus::transaction::validity::collect_lock_scripts::CollectLockScriptsWitness;
use neptune_consensus::transaction::validity::collect_type_scripts::CollectTypeScriptsWitness;
use neptune_consensus::transaction::validity::kernel_to_outputs::KernelToOutputsWitness;
use neptune_consensus::transaction::validity::removal_records_integrity::RemovalRecordsIntegrityWitness;
use neptune_primitives::mast_hash::MastHash;
use neptune_primitives::triton_vm::prelude::*;
use proptest::strategy::Strategy;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;
use serde::Deserialize;
use serde::Serialize;

const NUM_INPUTS: usize = 4;
const NUM_OUTPUTS: usize = 4;

/// One announcement, as in neptune-core's fixture of the common transaction
/// (`chaintx::test_helpers::deterministic_primitive_witness`).
const NUM_ANNOUNCEMENTS: usize = 1;

/// The JSON that `harness prove` reads: the harness's `ProverJob`.
#[derive(Serialize)]
struct ProverJob {
    program: Program,
    claim: Claim,
    nondeterminism: NonDeterminism,
}

/// The fields of the harness's `ProverOutput` that this benchmark reads.
#[derive(Deserialize)]
struct ProverOutput {
    proof: Proof,
    seconds: f64,
    peak_rss_bytes: u64,
}

/// The primitive witness of the transaction, the same on every run: the
/// first value that neptune-core's strategy draws from a deterministic test
/// runner.
fn primitive_witness() -> PrimitiveWitness {
    PrimitiveWitness::arbitrary_with_size_numbers(Some(NUM_INPUTS), NUM_OUTPUTS, NUM_ANNOUNCEMENTS)
        .new_tree(&mut TestRunner::deterministic())
        .unwrap()
        .current()
}

/// The provings of the `ProofCollection` of `witness`, each with its name, in
/// the order of `ProofCollection::produce`.
fn jobs(witness: &PrimitiveWitness) -> Vec<(String, ProverJob)> {
    fn job(witness: impl SecretWitness) -> ProverJob {
        ProverJob {
            program: witness.program(),
            claim: witness.claim(),
            nondeterminism: witness.nondeterminism(),
        }
    }

    let mut jobs = vec![
        (
            "RemovalRecordsIntegrity".to_string(),
            job(RemovalRecordsIntegrityWitness::from(witness)),
        ),
        (
            "CollectLockScripts".to_string(),
            job(CollectLockScriptsWitness::from(witness)),
        ),
        (
            "KernelToOutputs".to_string(),
            job(KernelToOutputsWitness::from(witness)),
        ),
        (
            "CollectTypeScripts".to_string(),
            job(CollectTypeScriptsWitness::from(witness)),
        ),
    ];

    let kernel_mast_hash = witness.kernel.mast_hash();
    for (i, lock_script) in witness.lock_scripts_and_witnesses.iter().enumerate() {
        let claim = Claim::new(lock_script.program.hash())
            .with_input(kernel_mast_hash.reversed().values().to_vec());
        let job = ProverJob {
            program: lock_script.program.clone(),
            claim,
            nondeterminism: lock_script.nondeterminism(),
        };
        jobs.push((format!("lock script {i}"), job));
    }

    let type_script_input = [
        kernel_mast_hash,
        Tip5::hash(&witness.input_utxos),
        Tip5::hash(&witness.output_utxos),
    ]
    .into_iter()
    .flat_map(|digest| digest.reversed().values())
    .collect::<Vec<_>>();
    for (i, type_script) in witness.type_scripts_and_witnesses.iter().enumerate() {
        let claim =
            Claim::new(type_script.program.hash()).with_input(type_script_input.clone());
        let job = ProverJob {
            program: type_script.program.clone(),
            claim,
            nondeterminism: type_script.nondeterminism(),
        };
        jobs.push((format!("type script {i}"), job));
    }

    jobs
}

/// Build the harness binary, with its default features, and return its path.
fn build_harness() -> PathBuf {
    let harness = Path::new(env!("CARGO_MANIFEST_DIR")).join("../harness");
    eprintln!("building the harness");
    let status = Command::new("cargo")
        .args(["build", "--release"])
        .current_dir(&harness)
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "building the harness failed");
    harness.join("target/release/harness")
}

/// Prove `job` in the harness's prover process, with `TVM_LDE_TRACE` set to
/// `lde_trace`. Panics if the process fails.
fn prove(harness: &Path, job: &ProverJob, lde_trace: &str) -> ProverOutput {
    let mut child = Command::new(harness)
        .arg("prove")
        .env("TVM_LDE_TRACE", lde_trace)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    serde_json::to_writer(&mut stdin, job).unwrap();
    stdin.flush().unwrap();
    drop(stdin);

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "the prover failed: {}", output.status);
    serde_json::from_slice(&output.stdout).unwrap()
}

fn main() {
    let harness = build_harness();
    let witness = primitive_witness();
    let jobs = jobs(&witness);

    println!(
        "{NUM_INPUTS} inputs, {NUM_OUTPUTS} outputs, {NUM_ANNOUNCEMENTS} announcement(s): \
         {} provings\n",
        jobs.len()
    );
    for (path, lde_trace) in [("caching", "cache"), ("frugal", "no_cache")] {
        println!("## {path} path (`TVM_LDE_TRACE={lde_trace}`)\n");
        println!("| proof | log₂ padded height | time (s) | peak memory (GB) |");
        println!("|-|-:|-:|-:|");
        let mut total_seconds = 0.0;
        let mut max_peak = 0;
        for (name, job) in &jobs {
            eprintln!("proving {name} on the {path} path");
            let output = prove(&harness, job, lde_trace);
            let log2_padded_height = output.proof.padded_height().unwrap().ilog2();
            let gigabytes = output.peak_rss_bytes as f64 / 1e9;
            println!(
                "| {name} | {log2_padded_height} | {:.2} | {gigabytes:.2} |",
                output.seconds
            );
            total_seconds += output.seconds;
            max_peak = max_peak.max(output.peak_rss_bytes);
        }
        println!(
            "| **total** | | **{total_seconds:.2}** | **{:.2}** |\n",
            max_peak as f64 / 1e9
        );
    }
}
