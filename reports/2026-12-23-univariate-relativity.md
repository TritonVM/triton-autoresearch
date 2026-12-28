# Comparison Report: Univariate Relativity

Idea I5 (TIP-0010), specification
[specs/univariate-relativity.md](../specs/univariate-relativity.md), on the
machine `avorai-k48`, 2026-12-23. The harness wrote the verdict to
[2026-12-23-univariate-relativity.json](2026-12-23-univariate-relativity.json);
every number below is copied from that file, from the table of the machine or
from the VM profiles, except where a line says it is computed.

## Verdict

The harness finds that the change does not improve performance. It leaves
both prover times and the frugal memory neutral, and degrades the caching
memory, the maximal row count and the proof size.

| Metric | Predecessor, 1st | Predecessor, 2nd | Predecessor, mean | Candidate | Classification |
| :--- | ---: | ---: | ---: | ---: | :--- |
| Time, caching (s) | 30.84 | 30.79 | 30.82 | 31.13 | neutral |
| Memory, caching (GB) | 28.40 | 28.39 | 28.40 | 28.69 | degrades |
| Time, frugal (s) | 32.58 | 33.09 | 32.84 | 32.75 | neutral |
| Memory, frugal (GB) | 7.01 | 7.06 | 7.04 | 7.10 | neutral |
| Maximal row count | 518183 | 518183 | 518183 | 521703 | degrades |
| Proof size (bytes) | 757408 | 757408 | 757408 | 765576 | degrades |

The change uses allowance A6, which permits degradations caused by the
instruction `write_pcs`, its evaluation argument and the new field of the
claim, and makes the merge conditional on a change that uses `write_pcs` and
improves performance against the predecessor of both. Section
[Allowance A6](#allowance-a6) checks its conditions. The status of the idea is
*passed (conditional)*: it waits for that application.

## Machine and Measurements

- CPU: 12th Gen Intel(R) Core(TM) i9-12900K
- Cores: 16
- Threads: 24
- RAM: 132375347200 bytes
- Kernel: 7.0.0-48-generic
- Transparent huge pages: `always [madvise] never`
- Rayon threads: 24
- Compiler: rustc 1.97.1 (8bab26f4f 2026-07-14)

The three rows of the table of the machine. The commits are those of
triton-vm, tasm-lib, twenty-first and triton-autoresearch. The last nine
columns are the table heights: Program, Processor, OpStack, Ram, JumpStack,
Hash, Cascade, Lookup, U32.

| # | Date | commits (tvm/tl/tf/th) | Time, caching (s, clock Hz) | Memory, caching (GB) | Time, frugal (s, clock Hz) | Memory, frugal (GB) | Proof size (bytes) | Max rows | log2 PH | Prog | Proc | OpSt | Ram | JmpSt | Hash | Casc | Lkup | U32 |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 13 | 2026-12-23 20:35 | 2792b852 / 4ebb4e27 / 48c9147c / 4f507e18 | 30.84 (17002 Hz) | 28.40 | 32.58 (16091 Hz) | 7.01 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |
| 14 | 2026-12-23 20:47 | 29f2d8fd / a80658a7 / 48c9147c / 4f507e18 | 31.13 (16842 Hz) | 28.69 | 32.75 (16008 Hz) | 7.10 | 765576 | 521703 | 19 | 139920 | 508364 | 521703 | 403006 | 508364 | 284498 | 65536 | 256 | 152537 |
| 15 | 2026-12-23 20:58 | 2792b852 / 4ebb4e27 / 48c9147c / 4f507e18 | 30.79 (17028 Hz) | 28.39 | 33.09 (15846 Hz) | 7.06 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |

**Features.** The harness, commit `4f507e18`, built both sides with the
feature `proof-hints`. Both sides run the workload of the specification:
$V_2$ verifies two different claims, from the base inputs $n$ and $n - 1$.

**Earlier rows.** Rows 10 to 12 are an earlier comparison of the same
predecessor with the candidate before tasm-lib `a80658a7`:

| # | Date | commits (tvm/tl/tf/th) | Time, caching (s, clock Hz) | Memory, caching (GB) | Time, frugal (s, clock Hz) | Memory, frugal (GB) | Proof size (bytes) | Max rows | log2 PH | Prog | Proc | OpSt | Ram | JmpSt | Hash | Casc | Lkup | U32 |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10 | 2026-12-23 18:12 | 2792b852 / 4ebb4e27 / 48c9147c / 4f507e18 | 31.14 (16837 Hz) | 28.41 | 32.78 (15995 Hz) | 7.01 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |
| 11 | 2026-12-23 18:27 | 29f2d8fd / 1ab6a505 / 48c9147c / 4f507e18 | 72.49 (14465 Hz) | 56.67 | 70.11 (14956 Hz) | 13.64 | 781464 | 529039 | 20 | 139950 | 516680 | 529039 | 403790 | 516680 | 290072 | 65536 | 256 | 165913 |
| 12 | 2026-12-23 18:38 | 2792b852 / 4ebb4e27 / 48c9147c / 4f507e18 | 31.01 (16908 Hz) | 28.41 | 32.95 (15913 Hz) | 7.02 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |

There the candidate's OpStack Table had 529039 rows, above $2^{19}$, so the
padded height of the recursion chain and of the workload doubled, and the
prover times and memories with it. Tasm-lib `a80658a7` makes the two leaf
loops of the STIR verifier carry the negated point, so that each of their 16
steps per leaf computes $\alpha - z$ or $\gamma - z$ with one addition
instead of a negation and an addition. Rows 13 to 15 measure the candidate
with it. The predecessor rows 10, 12, 13 and 15 agree in every deterministic
value.

## Bottlenecks

The ratios are computed from the heights.

| | Bottleneck | Height | Next bottleneck | Height | Ratio |
| :--- | :--- | ---: | :--- | ---: | ---: |
| Predecessor | OpStack | 518183 | Processor and JumpStack | 506654 | 1.0228 |
| Candidate | OpStack | 521703 | Processor and JumpStack | 508364 | 1.0262 |

The OpStack Table has 2585 rows of room below $2^{19}$ after the change,
computed.

## Where the Rows Come From

The VM profiles of rows 13 and 14 (`profiles/13-vm.md`, `profiles/14-vm.md`,
which Git ignores) give the rows of one verification. The workload verifies
twice; the OpStack heights are twice the profile's total plus 21 on both
sides.

| Table | Predecessor | Candidate | Difference |
| :--- | ---: | ---: | ---: |
| Processor | 253314 | 254169 | +855 |
| OpStack | 259081 | 260841 | +1760 |
| Ram | 198869 | 201501 | +2632 |
| U32 | 80334 | 80202 | -132 |

The OpStack rows by part, for the parts that differ by at least 200 rows:

| Part of `StarkVerify` | Predecessor | Candidate | Difference |
| :--- | ---: | ---: | ---: |
| Evaluation of the AIR constraints | 73475 | 75097 | +1622 |
| Main loop over the first-round queries | 13776 | 14784 | +1008 |
| Auxiliary table rows | 3615 | 4609 | +994 |
| `horner_of_two_rows_bfe_main` (in the main loop) | 2520 | 3192 | +672 |
| `stir_verify_k8` | 146424 | 144214 | -2210 |

The first four grow with the columns and constraints of the instruction: the
change raises the main columns from 384 to 385, the auxiliary columns from 94
to 96, and the constraints from 620 to 625. One auxiliary column is the
evaluation argument of `write_pcs`; degree lowering adds the other two. No
opcode avoids them: the twelve free opcodes with the instruction's indicator
bits give at least one more main and one more auxiliary column of degree
lowering. `stir_verify_k8` falls by the saving of `a80658a7`, about 2500
rows, less the sampling outside the base field and the resampling of
$\gamma$, about 400 rows net, both computed from the profiles.

Without the instruction's columns and constraints, the candidate's OpStack
Table would have about 513,000 rows (521703 less twice the 4296 rows of the four parts above), below the predecessor's, computed from
the profiles. The degradation of the row count is therefore caused by the
instruction. So are the larger proof, whose opened rows carry the three
columns at every first-round query, and the larger caching memory, whose
cached extension of the trace holds them.

## Soundness

At the trace lengths of the results table of the chapter STIR Soundness, as
$\log_2$:

| | Proven, $N = 2^{28}$ | Conjectured, $N = 2^{28}$ | Proven, $N = 2^{21}$ | Conjectured, $N = 2^{21}$ |
| :--- | ---: | ---: | ---: | ---: |
| Predecessor, $\varepsilon_\mathsf{IOP}$ | -81.54 | -135.50 | -81.83 | -140.04 |
| Candidate, $\varepsilon_\mathsf{IOP}$ | -81.54 | -135.49 | -81.83 | -140.04 |

The conjectured security level at $N = 2^{28}$ falls by 0.01 bits. The
instruction's columns and constraints lengthen the curves of rounds 2 and 4,
whose degree enters the conjectured bound as a factor: 484 to 487 for round
4, $\log_2(487/484) = 0.009$ bits, computed. The sampling of challenges
outside the base field multiplies every bound by at most $1 + 2^{-116}$
(chapter Soundness, section *Round-by-Round Errors*), which the table does not
show at two decimals. Claims with obligations have their own bound, in the
new chapter Obligation Soundness.

## Completeness

At $N = 2^{28}$ and $N = 2^{21}$, from the chapter Completeness:
$\log_2 \varepsilon_\mathsf{C} = -155.4$ and $-162.4$ with STIR, for both the
predecessor and the candidate. The chapter is unchanged. Its terms for bad
challenges are upper bounds on events that have probability 0 after the
change, since both verifiers sample those challenges outside the base field.

## Allowance A6

1. *The degradations are caused by the instruction, its evaluation argument
   and the new field of the claim.* Section
   [Where the Rows Come From](#where-the-rows-come-from) attributes the row
   count, the proof size and the caching memory to the three columns and five
   constraints; section [Soundness](#soundness) attributes the 0.01 bits.
2. *The change is merged only together with, or after, a change that uses
   `write_pcs` and improves performance against the predecessor of both.*
   Not yet met. The pull requests of this change wait for such a change.

## Allowances Used

- **A6**, conditional: the merge waits for an application of `write_pcs`.

## Reproduction

- Predecessor: triton-vm `2792b852` and tasm-lib `4ebb4e27`, the heads of
  the branches `autoresearch-i14`; twenty-first `48c9147c` (release v4.0.0).
  Candidate: triton-vm `29f2d8fd` and tasm-lib `a80658a7`, on the branches
  `univariate-relativity`. The harness: triton-autoresearch `4f507e18`.
- Commands, from `harness/`: `cargo run --release --features proof-hints --
  measure avorai-k48` for the predecessor, the candidate and the predecessor
  again, then `cargo run --release --features proof-hints -- compare
  univariate-relativity avorai-k48 13 14 15`.
- No other work ran on the machine while it measured.
