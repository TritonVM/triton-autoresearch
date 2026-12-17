# Comparison Report: Fixes of Four Defects Found by Audits

Idea I16, specification [specs/audit-fixes.md](../specs/audit-fixes.md), on
the machine `avorai-k48`, 2026-12-11. The harness wrote the verdict to
[2026-12-11-audit-fixes.json](2026-12-11-audit-fixes.json); every number
below is copied from that file, from the table of the machine or from the VM
profiles, except where a line says it is computed.

## Verdict

The harness finds that the change does not improve performance: it
degrades the maximal row count. The driver accepts the change under
allowance A4 of `AUTORESEARCH.md`, section *Allowances*, as section
[Allowance A4](#allowance-a4) explains.

| Metric | Predecessor, 1st | Predecessor, 2nd | Predecessor, mean | Candidate | Classification |
| :--- | ---: | ---: | ---: | ---: | :--- |
| Time, caching (s) | 70.95 | 68.98 | 69.97 | 69.44 | neutral |
| Memory, caching (GB) | 55.14 | 55.15 | 55.15 | 55.22 | neutral |
| Time, frugal (s) | 67.30 | 65.88 | 66.59 | 66.40 | neutral |
| Memory, frugal (GB) | 13.38 | 13.35 | 13.37 | 13.41 | neutral |
| Maximal row count | 636186 | 636186 | 636186 | 637396 | degrades |
| Proof size (bytes) | 767984 | 767984 | 767984 | 764744 | improves |

## Machine and Measurements

- CPU: 12th Gen Intel(R) Core(TM) i9-12900K
- Cores: 16
- Threads: 24
- RAM: 132375330816 bytes
- Kernel: 7.0.0-48-generic
- Transparent huge pages: `always [madvise] never`
- Rayon threads: 24
- Compiler: rustc 1.97.1 (8bab26f4f 2026-07-14)

The machine is the machine `avorai` of the report of idea I2 after an
upgrade of its kernel from 7.0.0-44 to 7.0.0-48. The harness refuses rows
whose machine record differs from that of the table, so the measurements of
this report start a new table.

The three rows of the table of the machine. The commits are those of
triton-vm, tasm-lib, twenty-first and triton-autoresearch. The last nine
columns are the table heights: Program, Processor, OpStack, Ram, JumpStack,
Hash, Cascade, Lookup, U32.

| # | Date | commits (tvm/tl/tf/th) | Time, caching (s, clock Hz) | Memory, caching (GB) | Time, frugal (s, clock Hz) | Memory, frugal (GB) | Proof size (bytes) | Max rows | log2 PH | Prog | Proc | OpSt | Ram | JmpSt | Hash | Casc | Lkup | U32 |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 2026-12-11 12:06 | 63d7e9ef / 8288bffe / dfc5ae84 / f7c3549b | 70.95 (14778 Hz) | 55.14 | 67.30 (15581 Hz) | 13.38 | 767984 | 636186 | 20 | 116220 | 597990 | 547115 | 636186 | 597990 | 277658 | 65536 | 256 | 86854 |
| 2 | 2026-12-11 12:18 | 804f9a21 / d60ad5dc / dfc5ae84 / f7c3549b | 69.44 (15101 Hz) | 55.22 | 66.40 (15792 Hz) | 13.41 | 764744 | 637396 | 20 | 116690 | 599682 | 547499 | 637396 | 599682 | 278972 | 65536 | 256 | 86629 |
| 3 | 2026-12-11 12:29 | 63d7e9ef / 8288bffe / dfc5ae84 / f7c3549b | 68.98 (15201 Hz) | 55.15 | 65.88 (15916 Hz) | 13.35 | 767984 | 636186 | 20 | 116220 | 597990 | 547115 | 636186 | 597990 | 277658 | 65536 | 256 | 86854 |

**Features.** The harness, commit `f7c3549b`, built the predecessor (rows
1 and 3) and the candidate (row 2) with the feature `proof-hints`: both
verify with STIR, whose `StarkVerify` takes the proof hints as a third
argument.

## Bottlenecks

The bottleneck is the tallest table and the next bottleneck the second
tallest. The ratios are computed from the heights.

| | Bottleneck | Height | Next bottleneck | Height | Ratio |
| :--- | :--- | ---: | :--- | ---: | ---: |
| Predecessor | Ram | 636186 | Processor and JumpStack | 597990 | 1.064 |
| Candidate | Ram | 637396 | Processor and JumpStack | 599682 | 1.063 |

## Where the Rows Come From

The VM profiles of rows 1 and 2 (`profiles/1-vm.md`, `profiles/2-vm.md`,
which Git ignores) attribute the Ram rows of one verification of
`StarkVerify` as follows. The differences are computed; the parts of
`StarkVerify` that the profiles do not list here have equal Ram rows.

| Part of `StarkVerify` | Predecessor | Candidate | Difference |
| :--- | ---: | ---: | ---: |
| Main loop over the first-round queries | 180600 | 180936 | +336 |
| Main table rows, `verify_Main_table_rows` | 31926 | 32010 | +84 |
| Evaluation of the AIR constraints | 29012 | 29149 | +137 |
| Division by the zerofiers | 5514 | 5532 | +18 |
| Inner product with the constraint weights | 3666 | 3678 | +12 |
| `inner_product_of_three_rows_with_weights` | 5640 | 5652 | +12 |
| Out-of-domain main row | 2288 | 2294 | +6 |
| Total | 318090 | 318695 | +605 |

The change adds one main column, the degree-lowering column of the new
initial constraint, and two constraints. The main column costs 4 Ram rows
per first-round query in the main loop and 1 in `verify_Main_table_rows`;
with 84 first-round queries, that is 336 and 84 rows. The other parts grow
with the number of constraints and columns. The two-to-one verifier
verifies twice, so the change adds 1,210 Ram rows, the measured difference
of the maximal row count.

The proof size of the workload falls by 3,240 bytes, although the
candidate's proof holds one more main column. This report does not
attribute the difference. A likely cause is that the query positions, which
the verifier derives from the proof by Fiat–Shamir, differ, and with them
the number of digests that the authentication paths of the queries share.

## Allowance A4

Allowance A4 relaxes rule 2 for every metric, for a change that removes a
noticeable disagreement between the VM and the AIR and contains nothing else.
The four defects of [specs/audit-fixes.md](../specs/audit-fixes.md) are such
disagreements: D1, D2 and D4 are soundness errors, and D3 is a completeness
error. Each occurs with probability 1, far above $2^{-81.54}$ and
$\varepsilon_\mathsf{C} = 2^{-155.4}$. For D1, D2 and D4, the trace of a false
claim satisfies every constraint, so the prover makes the verifier accept its
proof whatever the verifier's challenges. For D3, the Evaluation Argument
between the Processor Table and the Hash Table fails for every program that
begins with `merkle_step` or `merkle_step_mem`, so the honest prover fails on
every such claim. The change consists of their fixes, and the previous section
attributes every Ram row of the difference to the one new main column and
the two new constraints that the fixes add.

The allowance also relaxes the rule on immutable parameters for executions on
which the predecessor's VM and AIR disagree. The change of the VM in
[specs/audit-fixes.md](../specs/audit-fixes.md), section *The Change*,
changes the semantics of exactly the executions that reach the address of an
argument, and on these the predecessor's VM and AIR disagree.

## Soundness

At $N = 2^{28}$, from the chapters Soundness and STIR Soundness: the proven
$\lambda$ is 81.54 and the conjectured $\lambda$ 136.93 for both the predecessor and the
candidate. The number of constraints grows from 611 to 613, which changes
no rounded value of the chapter.

## Completeness

At $N = 2^{28}$, from the chapter Completeness: $\log_2
\varepsilon_\mathsf{C} = -155.4$ for both the predecessor and the
candidate.

## Allowances Used

- **A4.** Section [Allowance A4](#allowance-a4) gives how its conditions
  were checked.

## Reproduction

- Repositories, predecessor: triton-vm `63d7e9ef` and tasm-lib `8288bffe`
  on the branches `autoresearch-stir`, twenty-first `dfc5ae84` (branch
  `audit-fixes`). Candidate: triton-vm `804f9a21` and tasm-lib `d60ad5dc`
  on the branches `autoresearch-audit-fixes`, twenty-first `dfc5ae84`. The
  harness: triton-autoresearch `f7c3549b`. The commits of triton-vm after
  `804f9a21` on its branch change only the specification.
- After the measurement, the branches `autoresearch-audit-fixes` were rebased
  onto new commits on `autoresearch-stir`. In both repositories, one commit
  changes only the configuration of GitHub's CI, and the dependency on the
  branch `audit-fixes` of twenty-first is replaced by its release v4.0.0,
  which differs from `dfc5ae84` only in its changelog and version number. In
  triton-vm, two further commits satisfy rustfmt, the line-length check of
  the CI and clippy of Rust 1.100 without changing behavior. In tasm-lib, a
  further commit removes the two tests `decode_vec_array_u32_0` and
  `decode_vec_array_u64_0`, which encode lists of zero-length arrays that
  twenty-first `dfc5ae84` refuses to encode, and another computes the bound
  `max_hints_len` in `u64` instead of `usize`, which removes an overflow on
  32-bit targets and leaves the value on 64-bit targets unchanged. The measured candidate `804f9a21` and `d60ad5dc`
  corresponds to `0e37c0be` of triton-vm and `c8bec0d0` of tasm-lib.
- Commands, from `harness/`: `cargo run --release --features proof-hints --
  measure avorai-k48` for the predecessor and for the candidate, then
  `cargo run --release -- compare audit-fixes avorai-k48 1 2 3`.
- The A/A check passed on the first attempt, rows 1 to 3.
- The 1-minute load average of the machine was 1.42 when the attempt
  started and 22.37 after it ended, while it measured.
