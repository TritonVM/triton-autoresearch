//! The record of the machine and the commits of the repositories, which every
//! measurement carries (`AUTORESEARCH.md`, section *Measurement Procedure*,
//! items 1 and 3).

use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use serde::Deserialize;
use serde::Serialize;

/// The record of a machine, per section *Measurement Procedure*, item 1. Two
/// measurements are comparable only if their records are equal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Machine {
    /// The name that the driver chose for the machine.
    pub alias: String,
    /// The CPU model, from `lscpu`.
    pub cpu: String,
    /// The number of physical cores.
    pub cores: usize,
    /// The number of hardware threads.
    pub threads: usize,
    /// The total RAM in bytes, from `/proc/meminfo`.
    pub ram_bytes: u64,
    /// The kernel release.
    pub kernel: String,
    /// The transparent-huge-pages setting: the contents of
    /// `/sys/kernel/mm/transparent_hugepage/enabled`, where the active value
    /// is in brackets.
    pub transparent_hugepage: String,
    /// The number of threads of Rayon's global thread pool in the proving
    /// process.
    pub rayon_threads: usize,
    /// The version of `rustc`, which `rust-toolchain.toml` fixes.
    pub rustc: String,
}

/// The commit of every repository, abbreviated to 8 hexadecimal digits. A
/// commit carries the suffix `-dirty` if tracked files differ from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commits {
    pub triton_vm: String,
    pub tasm_lib: String,
    pub twenty_first: String,
    /// The commit of this repository, `triton-autoresearch`, which fixes the
    /// harness.
    pub harness: String,
}

/// The directory of this repository, `triton-autoresearch`.
pub fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Run a command in the directory of the harness, `harness/`, and return its
/// standard output, trimmed. Panics if the command fails.
///
/// The directory matters for `rustc`: rustup picks the toolchain from the
/// `rust-toolchain.toml` of the working directory, so in `harness/` it
/// reports the toolchain the harness was built with, wherever the binary is
/// run from.
pub fn command_output(program: &str, args: &[&str]) -> String {
    let output = Command::new(program)
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "`{program} {args:?}` failed");
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// The commits of `triton-vm`, `tasm-lib` and `twenty-first`, which lie next
/// to this repository, and of this repository itself.
///
/// For this repository, changes to `measurements/` and `reports/` do not
/// count as `-dirty`. The harness itself writes there: the first `measure`
/// of a comparison appends a row to the machine's table, and without the
/// exception the next two measurements would record a different harness
/// commit than the first.
pub fn commits() -> Commits {
    let root = repository_root();
    Commits {
        triton_vm: commit(&root.join("../triton-vm"), &[]),
        tasm_lib: commit(&root.join("../tasm-lib"), &[]),
        twenty_first: commit(&root.join("../twenty-first"), &[]),
        harness: commit(&root, &["measurements", "reports"]),
    }
}

impl Commits {
    /// Whether any of the four commits carries the suffix `-dirty`.
    pub fn any_dirty(&self) -> bool {
        [
            &self.triton_vm,
            &self.tasm_lib,
            &self.twenty_first,
            &self.harness,
        ]
        .iter()
        .any(|commit| commit.ends_with("-dirty"))
    }
}

/// The checked-out commit of the repository in `directory`, abbreviated to 8
/// hexadecimal digits, with the suffix `-dirty` if tracked files differ from
/// it. Changes inside the subdirectories `excluded` do not count.
fn commit(directory: &Path, excluded: &[&str]) -> String {
    let directory = directory.to_str().unwrap();
    // The first 8 digits of the full hash. `git rev-parse --short=8` would
    // give more digits where 8 are ambiguous in the repository.
    let mut commit = command_output("git", &["-C", directory, "rev-parse", "HEAD"]);
    commit.truncate(8);
    let exclusions: Vec<String> = excluded.iter().map(|d| format!(":(exclude){d}")).collect();
    let mut status = vec![
        "-C",
        directory,
        "status",
        "--porcelain",
        "--untracked-files=no",
        "--",
        ".",
    ];
    status.extend(exclusions.iter().map(String::as_str));
    let changes = command_output("git", &status);
    if !changes.is_empty() {
        commit.push_str("-dirty");
    }
    commit
}

/// The value of `key` in a line `key: value` of `/proc/meminfo` or of the
/// output of `lscpu`, or `None` if the line has another key.
fn value_of(line: &str, key: &str) -> Option<String> {
    let (k, v) = line.split_once(':')?;
    (k.trim() == key).then(|| v.trim().to_string())
}

/// Read the record of this machine from `lscpu`, `/proc`, `/sys` and
/// `rustc`, and give it the alias `alias`.
///
/// The number of Rayon threads is not read here but passed in as
/// `rayon_threads`: it must be the number in the prover process, which
/// reports it, since that is the process the record describes.
///
/// `lscpu` reads the CPU model and the topology on every architecture, unlike
/// the fields of `/proc/cpuinfo`, which differ between x86 and ARM.
pub fn this_machine(alias: &str, rayon_threads: usize) -> Machine {
    // `lscpu -p=CORE,SOCKET` prints one line `core,socket` per hardware
    // thread, after comment lines that start with `#`. A physical core is a
    // distinct pair (core, socket).
    let topology = command_output("lscpu", &["-p=CORE,SOCKET"]);
    let threads: Vec<&str> = topology.lines().filter(|l| !l.starts_with('#')).collect();
    let mut cores = threads.clone();
    cores.sort();
    cores.dedup();
    let cpu = command_output("lscpu", &[])
        .lines()
        .find_map(|l| value_of(l, "Model name"))
        .expect("`lscpu` reports no model name");

    let meminfo = fs::read_to_string("/proc/meminfo").unwrap();
    let ram_kibibytes: u64 = meminfo
        .lines()
        .find_map(|l| value_of(l, "MemTotal"))
        .and_then(|v| v.trim_end_matches(" kB").parse().ok())
        .expect("MemTotal in /proc/meminfo");

    let read = |path| fs::read_to_string(path).unwrap().trim().to_string();
    Machine {
        alias: alias.to_string(),
        cpu,
        cores: cores.len(),
        threads: threads.len(),
        ram_bytes: 1024 * ram_kibibytes,
        kernel: read("/proc/sys/kernel/osrelease"),
        transparent_hugepage: read("/sys/kernel/mm/transparent_hugepage/enabled"),
        rayon_threads,
        rustc: command_output("rustc", &["--version"]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_record_of_this_machine_is_complete() {
        let machine = this_machine("test", 1);
        assert!(!machine.cpu.is_empty());
        assert!(0 < machine.cores && machine.cores <= machine.threads);
        assert!(machine.rustc.starts_with("rustc "));
    }
}
