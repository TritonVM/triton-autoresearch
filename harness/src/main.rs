//! The measurement harness of `AUTORESEARCH.md`, section 2 (Performance).
//!
//! # What it measures
//!
//! The harness measures one state of the three side-by-side clones
//! `triton-vm`, `tasm-lib` and `twenty-first`: whichever commits are checked
//! out. A measurement consists of
//!
//! - the six metrics of section *Metrics*, as the fields of
//!   [`measure::Metrics`]: the prover time and the peak memory on the caching
//!   path (`time_caching`, `memory_caching`), the same two on the frugal path
//!   (`time_frugal`, `memory_frugal`), the largest table height of the
//!   workload's execution trace (`max_row_count`), and the size of the proof
//!   of the workload (`proof_size`), all measured on the workload, two-to-one
//!   recursive verification;
//! - the nine table heights of the workload's execution trace;
//! - the date, and the commit of every repository.
//!
//! Every measurement is one row in the table of the machine it was taken on,
//! in the file `measurements/<alias>.md`; module [`table`] lists the columns.
//! The record of the machine stands once, above its table.
//!
//! # Commands
//!
//! ```sh
//! cargo run --release -- measure <machine alias>
//! cargo run --release -- compare <name> <machine alias> <predecessor row> <candidate row> <predecessor row>
//! ```
//!
//! `measure` appends one measurement, a [`measure::Measurement`], to the table
//! of the machine. Module [`measure`] lists its steps.
//!
//! `compare` reads three rows of the table of one machine, by their numbers:
//! the predecessor, the candidate, and the predecessor again. It applies the measurement procedure
//! of section *Measurement Procedure* and the acceptance rule of section *When
//! a Change Improves a Metric*, and writes the verdict to
//! `reports/<YYYY-MM-DD>-<name>.json`. Module [`compare`] lists its steps.
//! The agent writes the report for people around it.
//!
//! Every proving runs in a separate process: the harness binary, started
//! again with the hidden command `prove`, reads a [`prover::ProverJob`] from
//! standard input and writes the proof, its time and its peak memory to
//! standard output. Module [`prover`] explains why.
//!
//! Every measurement also writes three profiles to `profiles/`, which Git
//! ignores: how many clock cycles every TASM procedure of the single
//! verifier takes, and how much time every routine of the prover takes on
//! either prover path. Module [`measure`] describes them.
//!
//! # Modules
//!
//! - [`programs`]: the programs that the harness proves, the base program,
//!   the single verifier and the two-to-one verifier, and their witnesses.
//! - [`prover`]: proving in a separate process.
//! - [`measure`]: the command `measure`.
//! - [`machine`]: the machine record and the commits of the repositories.
//! - [`table`]: the table of measurements of one machine.
//! - [`compare`]: the command `compare`.

mod compare;
mod machine;
mod measure;
mod programs;
mod prover;
mod table;

// The derive macros `BFieldCodec` and `TasmObject` refer to these crates
// through the crate root, so they must be names there. Clippy does not see
// the macros' use of `tasm_lib` and calls the import redundant.
#[allow(clippy::single_component_path_imports)]
use tasm_lib;
use tasm_lib::triton_vm;
use tasm_lib::twenty_first;

use std::path::PathBuf;

use clap::Parser;
use clap::Subcommand;

/// The measurement harness of `AUTORESEARCH.md`, section 2 (Performance).
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Measure the checked-out code and append the measurement as a row to
    /// the table of the machine, `measurements/<ALIAS>.md`.
    Measure {
        /// The name of this machine.
        alias: String,
    },
    /// Compare a candidate with its predecessor, measured before and after
    /// it, and write the verdict to `reports/<YYYY-MM-DD>-<NAME>.json`.
    Compare {
        /// The name of the change, used in the file name of the verdict.
        name: String,
        /// The machine whose table holds the three rows.
        alias: String,
        /// The row of the first measurement of the predecessor.
        predecessor_1: usize,
        /// The row of the measurement of the candidate.
        candidate: usize,
        /// The row of the second measurement of the predecessor.
        predecessor_2: usize,
    },
    /// The prover process, which `measure` starts; see module `prover`.
    #[command(hide = true)]
    Prove {
        /// Also write triton-vm's prover profile to this file.
        #[arg(long, value_name = "PATH")]
        profile: Option<PathBuf>,
    },
}

fn main() {
    let result = match Cli::parse().command {
        Command::Measure { alias } => measure::measure(&alias),
        Command::Compare {
            name,
            alias,
            predecessor_1,
            candidate,
            predecessor_2,
        } => compare::compare(&name, &alias, [predecessor_1, candidate, predecessor_2]),
        Command::Prove { profile } => {
            prover::prove_job_from_stdin(profile.as_deref());
            Ok(())
        }
    };
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
}
