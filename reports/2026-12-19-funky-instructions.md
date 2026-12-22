# Comparison Report: Univariate Batching with Two Horner-Step Instructions

Idea I14, specification [specs/funky-instructions.md](../specs/funky-instructions.md),
on the machine `avorai-k48`, 2026-12-19. The harness wrote the verdict to
[2026-12-19-funky-instructions.json](2026-12-19-funky-instructions.json);
every number below is copied from that file, from the table of the machine or
from the VM profiles, except where a line says it is computed.

## Verdict

The harness finds that the change improves performance. It improves all six
metrics, and degrades none.

| Metric | Predecessor, 1st | Predecessor, 2nd | Predecessor, mean | Candidate | Classification |
| :--- | ---: | ---: | ---: | ---: | :--- |
| Time, caching (s) | 68.93 | 68.90 | 68.92 | 30.58 | improves |
| Memory, caching (GB) | 55.26 | 55.22 | 55.24 | 28.42 | improves |
| Time, frugal (s) | 66.55 | 65.96 | 66.26 | 32.63 | improves |
| Memory, frugal (GB) | 13.36 | 13.36 | 13.36 | 7.22 | improves |
| Maximal row count | 637396 | 637396 | 637396 | 518183 | improves |
| Proof size (bytes) | 764744 | 764744 | 764744 | 757568 | improves |

The change uses allowance A5, which permits a loss of the conjectured
security level. Section [Allowance A5](#allowance-a5) checks its conditions,
all of which are met.

## Machine and Measurements

- CPU: 12th Gen Intel(R) Core(TM) i9-12900K
- Cores: 16
- Threads: 24
- RAM: 132375347200 bytes
- Kernel: 7.0.0-48-generic
- Transparent huge pages: `always [madvise] never`
- Rayon threads: 24
- Compiler: rustc 1.97.1 (8bab26f4f 2026-07-14)

The machine is the machine `avorai-k48` of the report of idea I16. Its RAM
size is 16384 bytes larger than the size recorded there, within the 1 % that
item 1 of section *Measurement Procedure* allows.

The three rows of the table of the machine. The commits are those of
triton-vm, tasm-lib, twenty-first and triton-autoresearch. The last nine
columns are the table heights: Program, Processor, OpStack, Ram, JumpStack,
Hash, Cascade, Lookup, U32.

| # | Date | commits (tvm/tl/tf/th) | Time, caching (s, clock Hz) | Memory, caching (GB) | Time, frugal (s, clock Hz) | Memory, frugal (GB) | Proof size (bytes) | Max rows | log2 PH | Prog | Proc | OpSt | Ram | JmpSt | Hash | Casc | Lkup | U32 |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 | 2026-12-19 09:37 | e369a897 / 733c7252 / 48c9147c / 66765728 | 68.93 (15212 Hz) | 55.26 | 66.55 (15755 Hz) | 13.36 | 764744 | 637396 | 20 | 116690 | 599682 | 547499 | 637396 | 599682 | 278972 | 65536 | 256 | 86629 |
| 8 | 2026-12-19 09:46 | 5cd74e5a / 4107ca99 / 48c9147c / 66765728 | 30.58 (17143 Hz) | 28.42 | 32.63 (16066 Hz) | 7.22 | 757568 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 80787 |
| 9 | 2026-12-19 09:57 | e369a897 / 733c7252 / 48c9147c / 66765728 | 68.90 (15219 Hz) | 55.22 | 65.96 (15897 Hz) | 13.36 | 764744 | 637396 | 20 | 116690 | 599682 | 547499 | 637396 | 599682 | 278972 | 65536 | 256 | 86629 |

**Features.** The harness, commit `66765728`, built the predecessor (rows 7
and 9) and the candidate (row 8) with the feature `proof-hints`: both verify
with STIR, whose `StarkVerify` takes the proof hints as a third argument.

**Earlier rows.** Rows 1 to 6 of the table are earlier attempts at this
comparison and decide nothing. In rows 1 to 3 the harness repository was
dirty, because building the harness updates `harness/Cargo.lock` and the lock
had not been committed; `compare` refuses a measurement whose repository is
dirty. Rows 4 to 6 were measured after the commit `66765728` of that lock,
and failed the A/A check of item 4 of section *Measurement Procedure*: the
peak memory of the frugal path was 13.40 GB in row 4 and 13.59 GB in row 6, a
ratio outside the noise margin 0.01 for memory. Rows 7 to 9 are the repeated
comparison. The deterministic metrics, the proof size and all nine table
heights, are identical in all six rows of the predecessor and in both rows of
the candidate. The time and memory metrics of every predecessor row lie
within the noise margins of row 7, with the one exception that failed the
check, the frugal memory of row 6.

## The Padded Height

The workload is the two-to-one recursive verifier on two copies of
`chain[j]`, where `chain[j]` is the first proof of the recursion chain whose
padded height is a fixed point. Both sides start from the same base input,
104856, which the harness finds by binary search.

| | Padded heights of the chain | $j$ | Padded height of `chain[j]` |
| :--- | :--- | ---: | ---: |
| Predecessor | 1048576, 1048576 | 0 | $2^{20}$ |
| Candidate | 1048576, 524288, 524288 | 1 | $2^{19}$ |

The predecessor's chain is a fixed point at $2^{20}$: verifying a proof of
padded height $2^{20}$ needs $2^{20}$ rows again. The candidate's chain
descends once and is a fixed point at $2^{19}$. Each side is therefore
measured at its own fixed point, which is the steady state of a chain of
recursive proofs on that side.

The improvement in time follows from the padded height and the clock speed,
the padded height divided by the time, which the table gives for each row.
Both are computed here. On the caching path the mean clock speed of the
predecessor is 15215.5 Hz against the candidate's 17143 Hz, a factor 1.1267,
and $0.5 / 1.1267 = 0.4438$ against the measured ratio of the times,
$30.58 / 68.92 = 0.4437$. On the frugal path the clock speeds are 15826.0 Hz
and 16066 Hz, a factor 1.0152, and $0.5 / 1.0152 = 0.4925$ against the
measured $32.63 / 66.26 = 0.4925$. So the time falls by the factor one half
of the padded height, divided by a gain of 12.67 % in rows per second on the
caching path and 1.52 % on the frugal path.

The candidate's maximal row count, 518183, is 6105 rows below $2^{19} =
524288$, which is 1.16 % of it. A workload 1.16 % larger than this one would
have padded height $2^{20}$ on the candidate as well, and would show the gain
in rows per second alone.

## Bottlenecks

The bottleneck is the tallest table and the next bottleneck the second
tallest. The ratios are computed from the heights.

| | Bottleneck | Height | Next bottleneck | Height | Ratio |
| :--- | :--- | ---: | :--- | ---: | ---: |
| Predecessor | Ram | 637396 | Processor and JumpStack | 599682 | 1.0629 |
| Candidate | OpStack | 518183 | Processor and JumpStack | 506654 | 1.0228 |

The change moves the bottleneck from the Ram Table to the OpStack Table. The
Ram Table falls from 637396 rows to 397742, by 37.6 %, and is then the
fourth tallest of the nine.

## Where the Rows Come From

The VM profiles of rows 7 and 8 (`profiles/7-vm.md`, `profiles/8-vm.md`,
which Git ignores) give the rows of one verification of `StarkVerify`. The
workload verifies twice, and the sums below are twice the profile's total
plus a constant: 6 Ram rows, 58 Processor rows and 41 OpStack rows, the same
on both sides.

| Table | Predecessor | Candidate | Difference |
| :--- | ---: | ---: | ---: |
| Processor | 299812 | 253298 | -46514 |
| OpStack | 273729 | 259071 | -14658 |
| Ram | 318695 | 198868 | -119827 |
| Hash | 104479 | 100273 | -4206 |
| U32 | 86146 | 80304 | -5842 |

The Ram rows by part of `StarkVerify`, for the parts that differ by more than
300 rows:

| Part of `StarkVerify` | Predecessor | Candidate | Difference |
| :--- | ---: | ---: | ---: |
| Main loop over the first-round queries | 180936 | 63588 | -117348 |
| `inner_product_of_three_rows_with_weights_X` | 5652 | 0 | -5652 |
| `inner_product_of_613_xfes` | 3678 | 0 | -3678 |
| `horner_of_two_rows_xfe_main` | 0 | 2892 | +2892 |
| `horner_of_620_xfes` | 0 | 1872 | +1872 |
| `sample_scalars`, two call sites | 3284 | 0 | -3284 |
| Auxiliary table rows | 23022 | 24794 | +1772 |
| Main table rows | 32010 | 33528 | +1518 |
| Quotient table rows | 1350 | 2615 | +1265 |
| Evaluation of the AIR constraints | 29149 | 30129 | +980 |
| `stir_verify_k8` | 30695 | 30307 | -388 |

The main loop accounts for 117348 of the 119827 Ram rows, that is 97.9 %.
Within it, one call disappears and one appears:

| Part of the main loop | Processor | Ram |
| :--- | ---: | ---: |
| `inner_product_of_three_rows_with_weights_Bfe`, predecessor | 40320 | 173544 |
| `horner_of_two_rows_bfe_main`, candidate | 15120 | 56952 |
| `inner_product_of_4_xfes`, both sides | 1848 | 4032 |

`inner_product_of_4_xfes` costs 48 Ram rows per call and has 4032 Ram rows in
the main loop on both sides, so both sides run 84 iterations of the loop,
one per first-round query. The comparison of the two other rows is therefore
per query, and is not an effect of the differing padded heights: the
predecessor spends 2066 Ram rows and 480 Processor rows per query on
combining the rows of a query with the batching weights, the candidate 678
and 180.

The predecessor samples one weight per column and reads it from memory, two
Ram rows per weight. The candidate derives the weights as the powers of one
indeterminate, and `b_horner3` and `x_horner3` keep the accumulator and the
powers in the stack registers, so a column costs the Ram rows of reading the
column's value alone. This is the change's principal effect on the row
counts, and the reason the Ram Table ceases to be the bottleneck.

The parts that grow do so with the number of columns and constraints, which
the change raises from 380 main and 91 auxiliary columns to 384 and 94, and
from 613 constraints to 620. The disappearance of `sample_scalars` and of the
two inner products, and the appearance of the two Horner evaluations, are the
same substitution outside the main loop.

The proof size of the workload falls by 7176 bytes, or 0.94 %, although the
padded height falls by a factor two. This report does not attribute the
difference. The proof holds the openings of 84 first-round queries in both
cases, and their authentication paths are one digest shorter at the smaller
padded height.

## Soundness

At the trace lengths of the results table of the chapter STIR Soundness,
which is the chapter of the default low-degree test, as $\log_2$:

| | Proven, $N = 2^{28}$ | Conjectured, $N = 2^{28}$ | Proven, $N = 2^{21}$ | Conjectured, $N = 2^{21}$ |
| :--- | ---: | ---: | ---: | ---: |
| Predecessor, $\varepsilon_\mathsf{IOP}$ | -81.54 | -136.93 | -81.83 | -142.74 |
| Candidate, $\varepsilon_\mathsf{IOP}$ | -81.54 | -135.50 | -81.83 | -140.04 |
| Loss in bits, computed | 0 | 1.43 | 0 | 2.70 |

The proven security level does not change at either length. In the proven
regime the query terms determine $\varepsilon_\mathsf{IOP}$, and they do not
depend on the batching.

The two terms that univariate batching changes:

| Term | Round | Proven, $2^{28}$ | Conjectured, $2^{28}$ | Proven, $2^{21}$ | Conjectured, $2^{21}$ |
| :--- | :--- | ---: | ---: | ---: | ---: |
| $\varepsilon_\kappa$, predecessor | 2 | -173.0 | -175.4 | -170.0 | -171.6 |
| $\varepsilon_\kappa$, candidate | 2 | -165.6 | -167.2 | -163.5 | -164.9 |
| $\varepsilon_{\mu\nu\gamma}$, predecessor | 4 | -99.6 | -143.4 | -100.6 | -146.6 |
| $\varepsilon_{\mu\nu\gamma}$, candidate | 4 | -97.4 | -136.6 | -98.7 | -141.3 |

Round 2 loses 6.5 to 8.2 bits and round 4 loses 1.9 to 6.8 bits, yet
$\varepsilon_\mathsf{IOP}$ loses at most 2.70. Round 2's term stays more than
24 bits below $\varepsilon_\mathsf{IOP}$ at every length and in both regimes,
so it is never a summand that matters. Round 4's term is the one that
determines the loss. The other terms of the two chapters improve, because the
code chooses the slack $\eta$ anew for the candidate: at $N = 2^{28}$ in the
conjectured regime it moves from $2^{-3.90}$ to $2^{-3.80}$, and
$\varepsilon_\mathsf{Ext}$, $\varepsilon_{\boldsymbol{\chi}}$,
$\varepsilon_\alpha$ and $\varepsilon_\mathsf{fold}$ each improve by 1.1 to 5.7
bits. The loss of $\varepsilon_\mathsf{IOP}$ is the net of these.

Allowance A5 requires the sum of the degrees of the curves of each round that
the change batches univariately. A curve's degree is one less than the number
of objects it batches.

| Round | Indeterminate | Objects | Count | Degree |
| ---: | :--- | :--- | ---: | ---: |
| 2 | $\kappa$ | AIR constraints | 620 | 619 |
| 4 | $\gamma$ | DEEP words, one per point | 4 | 3 |
| 4 | $\mu$ | Trace columns, main and auxiliary | 478 | 477 |
| 4 | $\nu$ | Randomized quotient segments, $k + 1$ | 5 | 4 |

The sum for round 2 is 619 and for round 4 is 484. The code holds the second
as `deep_curve_degrees`.

## Allowance A5

Allowance A5 relaxes rule 1 for the conjectured security level. Its
conditions, and how each was checked:

1. *The change batches univariately,* as A5 defines it: in rounds 2 and 4 the
   verifier samples one indeterminate per batched family, and the weight of
   the $i$-th object of a family is the $i$-th power of its indeterminate.
   The chapter Soundness states this for both rounds, and the table of curve
   degrees above names the four families.
2. *The proven security level does not fall.* It is -81.54 at $N = 2^{28}$
   and -81.83 at $N = 2^{21}$ on both sides, unchanged.
3. *The conjectured security level falls by at most 1.5 bits at
   $N = 2^{28}$ and by at most 3 bits at every other trace length of the
   results table.* It falls by 1.43 bits at $N = 2^{28}$, from -136.93 to
   -135.50, and by 2.70 bits at $N = 2^{21}$, from -142.74 to -140.04. The
   results table has these two lengths.
4. *The loss is only the loss that univariate batching causes.* Round 4's
   curves have degrees summing to 484. With the predecessor's column counts,
   380 main and 91 auxiliary, the sum would be 477. In the exponential form
   of the conjecture the degree enters as a factor, so the four new main
   columns and three new auxiliary columns of the two instructions account
   for $\log_2(484/477) = 0.021$ bits of the 1.43, and univariate batching
   for the rest. No other part of the change touches a soundness term.

**The limit at $N = 2^{21}$.** When A5 was granted, on 2026-12-18, its limit
named $N = 2^{28}$ alone, where this change loses 1.43 bits. The measurement
found a loss of 2.70 bits at $N = 2^{21}$, which that limit did not permit:
rule 1 requires both security levels to be at least as large as at the
predecessor at every length, and A5 relaxed it at one length and for no
other loss. On 2026-12-19 the driver extended the limit to the other trace
lengths of the results table, at 3 bits, and A5 now records both the grant
and the extension.

The loss is larger at $N = 2^{21}$ because round 4's term sits further below
the term that determines $\varepsilon_\mathsf{IOP}$ there, so more of the
round's loss reaches the sum. The security level at $N = 2^{21}$ is 140.04
bits after the change, still 4.54 bits above the level at $N = 2^{28}$.

## Completeness

At $N = 2^{28}$ and $N = 2^{21}$, from the chapter Completeness:
$\log_2 \varepsilon_\mathsf{C} = -155.4$ and $-162.4$ with STIR, and $-155.5$
and $-162.5$ with FRI, for both the predecessor and the candidate. The
chapter is byte-for-byte identical on the two sides.

## Allowances Used

- **A5.** Section [Allowance A5](#allowance-a5) gives how each of its four
  conditions was checked. The limit of condition 3 was extended on
  2026-12-19, by the driver, to cover the loss at $N = 2^{21}$.

## Reproduction

- Repositories, predecessor: triton-vm `e369a897` (branch `autoresearch`,
  its head), tasm-lib `733c7252` (branch `autoresearch`, the merge of PR
  #174), twenty-first `48c9147c` (release v4.0.0). Candidate: triton-vm
  `5cd74e5a` and tasm-lib `4107ca99`, both on the branches
  `autoresearch-i14`, twenty-first `48c9147c`. The harness:
  triton-autoresearch `66765728`.
- The candidate is one commit of tasm-lib and three commits of triton-vm
  above the predecessor. Of the three, `d2b8438f` is the change;
  `275c5895` repairs what two audits found, in the specification and in the
  code that computes the soundness numbers; `5cd74e5a` changes the
  specification alone.
- The branches have since moved past what was measured, to triton-vm
  `1a83ecaa` and tasm-lib `4ebb4e27`. Neither commit changes a measured
  quantity: `1a83ecaa` drops the sensitivity table of the chapter on
  soundness and the form of the conjecture that only that table used, and
  `4ebb4e27` is the patch named in the next bullet. The numbers of this
  report are those of `5cd74e5a` and `4107ca99`.
- tasm-lib `4107ca99` patches `triton-vm` to the path
  `../triton-vm/triton-vm`, because the branch `autoresearch-i14` of
  triton-vm was not yet pushed when the suite had to run. The harness patches
  `triton-vm`, `tasm-lib` and `twenty-first` to the checkouts next to it in
  any case, so both sides were built from the checkouts named above. The
  patch names the branch as of tasm-lib `4ebb4e27`.
- Commands, from `harness/`: `cargo run --release --features proof-hints --
  measure avorai-k48` for the predecessor, the candidate and the predecessor
  again, then `cargo run --release -- compare funky-instructions avorai-k48
  7 8 9`.
- The A/A check passed on the second attempt, rows 7 to 9. The first attempt,
  rows 4 to 6, failed it; section [Machine and
  Measurements](#machine-and-measurements) gives the values.
- The 1-minute load average of the machine was 1.48 when the attempt started.
  No other work ran on the machine while it measured.
