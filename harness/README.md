# Harness

The harness performs the measurements of section
[Performance](../AUTORESEARCH.md#2-performance). It measures the side-by-side
clones of `triton-vm`, `tasm-lib` and `twenty-first` as they are checked out,
and uses the toolchain of `triton-vm:rust-toolchain.toml`.

## Reading the Code

```sh
cargo doc --no-deps --document-private-items --open
```

The documentation of the crate root (`src/main.rs`) describes what a
measurement contains, the commands, and the modules. Each module lists its
steps in order and names the function for each step:

- `src/programs.rs`: the base program, the single verifier and the
  two-to-one verifier, each with its witness, from which follow the claim and
  the nondeterminism.
- `src/prover.rs`: the prover job, and proving it in a separate process.
- `src/measure.rs`: the command `measure`.
- `src/machine.rs`: the machine record and the commits of the repositories.
- `src/table.rs`: the table of measurements of one machine, and its columns.
- `src/compare.rs`: the command `compare`.

## Measure

```sh
cargo run --release -- measure <machine alias>
```

The structure follows neptune-core. A program returns its code together with
the library of tasm-lib snippets it calls. A witness holds what the program
reads, and yields the claim and the nondeterminism. A prover job (program,
claim, nondeterminism) goes as JSON to the standard input of a prover
process, the harness binary started again with the hidden command `prove`.
The prover process proves the job and writes the proof, the wall-clock time of
`VM::trace_execution` plus proving, and its own `ru_maxrss` to standard
output. The command `measure` proves nothing in its own process, because on
Linux a child's `ru_maxrss` includes the parent's peak at the time of `fork`;
`src/prover.rs` explains this. The command

1. builds the harness binary a second time, with triton-vm's prover profiler
   compiled in;
2. computes the base input by binary search;
3. proves two recursion chains, from the base input `n` and from `n - 1`,
   until both have reached their fixed point at index `j`;
4. runs the single verifier on `chain[j]` for the VM profile, and records
   nothing else from it;
5. proves the workload, the two-to-one verifier on `chain[j]` and `chain'[j]`,
   once with `TVM_LDE_TRACE=cache` and once with `TVM_LDE_TRACE=no_cache`,
   for the time, the peak memory and the nine table heights of the workload;
6. proves the workload twice more with the profiling build, untimed, for the
   prover profiles.

The command appends the measurement as one row to the table of the machine,
`measurements/<machine alias>.md`. A row holds the date, the commit of every
repository (with `-dirty` if tracked files are modified), the six metrics,
and the nine table heights of the workload. Each time cell also shows the
clock speed, the padded height divided by the time, for example
`86.62 (12105 Hz)`. The machine record stands once, above the table.
If the record of the machine no longer matches the record in the file, for
example after a kernel update, the command fails, and the driver chooses a
new alias.

Every measurement also writes three profiles to `profiles/`, named after the
number of its row. Git ignores this directory.

- `<row>-vm.md`: for every TASM procedure of the single verifier, the clock
  cycles its calls take, and the rows they add to the OpStack, Ram, Hash and
  U32 tables.
- `<row>-prover-caching.txt` and `<row>-prover-frugal.txt`: for every routine
  of the prover, the time it takes on that prover path.

### The feature `proof-hints`

A `StarkVerify` that verifies STIR takes the argument `*proof_hints` and reads
the proof hints from memory at that address. Build the harness with

```sh
cargo run --release --features proof-hints -- measure <machine alias>
```

for such a `StarkVerify`, and without the feature for one with the arguments
`*claim *proof` only. With the feature, the verifiers pass the address of
each proof's hints, and the nondeterminism writes the hints there; module
`programs` gives the addresses. The profiling binary is built with the same
feature. The table does not record the feature, so the report of a
comparison names it for each side.

### The feature `plonk-air`

The feature `plonk-air` implies `proof-hints`. With it, the two-to-one
verifier defers the AIR relation of both proofs to a PLONK proof, which
tasm-lib's `PlonkChecks` checks, and writes three evaluation obligations,
which the claim of the workload holds:

```sh
cargo run --release --features plonk-air -- measure <machine alias>
```

The obligations are direct for proofs of padded height 2¹⁹, the padded height
of the workload; module `programs` explains this. The profiling binary is
built with the same feature.

## Compare

Check out the predecessor in every repository, measure it, check out the
candidate, measure it, check out the predecessor again, and measure it again.
Leave this repository on the same commit throughout, so that the three
measurements use the same harness. Then run, with the numbers of the three
rows in the table of the machine,

```sh
cargo run --release -- compare <name> <machine alias> <predecessor row> <candidate row> <predecessor row>
```

The command fails if the row numbers do not increase in the order
predecessor, candidate, predecessor, if a commit is marked `-dirty`, if the
harness commits differ, if the candidate has the predecessor's commits, if
the two predecessor measurements disagree on a commit, the proof size or a
table height, or if the A/A check of item 4 fails. Changes that the harness
itself makes in `measurements/` and `reports/` do not mark this repository
`-dirty`. Otherwise it writes the verdict to
`reports/<YYYY-MM-DD>-<name>.json`: every metric's values and
classification, and whether the change improves performance per section
[When a Change Improves a Metric](../AUTORESEARCH.md#when-a-change-improves-a-metric).
The command writes nothing else. The agent writes the report for people,
`reports/<YYYY-MM-DD>-<name>.md`, and the changelog row, per item 7 of
section [Measurement Procedure](../AUTORESEARCH.md#measurement-procedure)
and section [Changelog](../AUTORESEARCH.md#7-changelog).
