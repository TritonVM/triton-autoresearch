# I7: LogUp-GKR for Split-and-Lookup: Cost Estimate

This file is not yet a specification in the sense of section
[Specifications](../AUTORESEARCH.md#specifications). It records an estimate of
the effect of idea I7 on the metrics, made on 2026-12-25 before any
implementation, and the circumstances under which the idea should be
investigated again. The estimate concluded that the idea fails rule 2 on the
current workload, so the idea stays *proposed* and was not implemented.

## Scope of the Estimate

The estimate covers the lookups of the Tip5 S-box, which the Hash table
performs on 16-bit limbs through the Cascade table and the Cascade table
performs on 8-bit limbs through the Lookup table. These lookups use 19
auxiliary columns:

- the 16 columns `CascadeState{0..3}{Highest,MidHigh,MidLow,Lowest}ClientLogDerivative` of the Hash table;
- the 2 columns `HashTableServerLogDerivative` and `LookupTableClientLogDerivative` of the Cascade table;
- the column `CascadeTableServerLogDerivative` of the Lookup table.

The Lookup table's `PublicEvaluationArgument` is not a lookup and stays. None
of the 46 degree-lowering auxiliary columns depends on the 19 columns, so the
change removes exactly these 19. The master auxiliary table has about 94
columns, so the change removes about 20 % of them.

The numbers below come from the I14 change, triton-vm `2792b852` and tasm-lib
`4ebb4e27`: the table heights from its
[report](https://github.com/TritonVM/triton-autoresearch/blob/autoresearch-i14/reports/2026-12-19-funky-instructions.md) on branch `autoresearch-i14`, and the cycle counts
from the profile of the single verifier $V_1$ at the same commits. In this
workload the maximal row count is $H = 518183$ in the OpStack table, 6105 rows
below $2^{19}$, and the Processor table has 506654 rows, 17634 below $2^{19}$.
The two-to-one verifier $V_2$ runs $V_1$'s procedure twice. The padded height
therefore stays $2^{19}$ only if one verification grows by at most 3052 OpStack
rows and 8817 Processor rows.

## Recursive Verifier

The following table lists the estimated change in Processor cycles of one
verification. The savings scale the measured cycle counts of $V_1$ by the
fraction of the work that the 19 columns cause. The costs are estimates of
code that does not exist.

| Item | Basis | Processor cycles |
| :--- | :--- | ---: |
| Authentication of auxiliary rows | 19 of 94 columns of the 7308 cycles of `verify_Aux_table_rows` | −1.5k |
| Evaluation of the AIR constraints | assumed 6 % of the 47555 cycles of `air_constraint_evaluation` | −2.9k |
| DEEP terms of the 19 columns | assumed | −1k |
| GKR for the fractional sums | see below | +30k |
| Reduction of multilinear evaluation claims to the univariate commitments | see below | +12k |
| Total | | about +37k |

**GKR.** The fractional sum has $16 \cdot 2^{19}$ terms from the Hash table,
$2 \cdot 2^{19}$ from the Cascade table as client, $2^{19}$ from the Cascade
table as server and $2^{19}$ from the Lookup table as server, which is
$2^{23} + 2^{21}$ terms. Padded to $2^{24}$ terms, the GKR circuit has 24
layers, and layer $k$, for $k = 0, \ldots, 23$, runs a sumcheck of $k$ rounds,
which is $\sum_{k=0}^{23} k = 276$ rounds in total. Each round absorbs a
polynomial of degree 3 over $\mathbb{E}$, samples one challenge, checks the
round's sum and evaluates the polynomial at the challenge. The estimate
assumes 110 Processor cycles per round, so $276 \cdot 110 \approx 30\text{k}$.
The rounds also add about $276 \cdot 12 \approx 3.3\text{k}$ rows to the Hash
table, which is not the bottleneck.

**Reduction to univariate commitments.** GKR ends with claims about the
multilinear extensions of main columns at a point $r \in \mathbb{E}^{19}$.
Triton VM commits to columns as univariate polynomials. The estimate assumes
the method of the [LogUp-GKR book](https://hackmd.io/@plafer/ByuGXywwC) used by
Miden VM: an auxiliary column holding the Lagrange kernel of $r$, whose
constraints relate rows $i$ and $i + 2^j$ for $j = 0, \ldots, 18$, and an
auxiliary column holding the running inner product of the kernel with the
claimed columns. The kernel column is then opened at 19 points in addition to
the two of every other column. With about 80 first-round queries of the
low-degree test and about 8 cycles per DEEP term, the extra points cost
$80 \cdot 19 \cdot 8 \approx 12\text{k}$ cycles.

**Consequence.** The net change of about +37k Processor cycles per
verification exceeds the 8817 that keep the padded height at $2^{19}$. In
$V_2$ the Processor table grows by about 74k rows, to about 581k, so the
padded height of the workload becomes $2^{20}$, which roughly doubles the
prover time on it. The change fails rule 2.

The conclusion does not depend on the assumed savings. Extending GKR to every
logarithmic-derivative and evaluation argument removes at most about 25k
cycles per verification, because the GKR circuit gains few layers, so the
costs stay above the savings.

## Prover

The committed width, counted in base-field elements, is 384 main columns and
about 282 for the auxiliary columns, 666 in total. Removing 19 auxiliary
columns removes 57, which is 8.6 %, and the two new auxiliary columns add 6
back. The time spent on low-degree extension, Merkle trees and quotients
shrinks accordingly. The GKR prover runs over $2^{24}$ terms. The estimated net
gain is about 5 % of the prover time at a fixed padded height, which is close
to the noise margin of 3 %. The doubling of the padded height of the workload
outweighs it.

## When to Investigate Again

The estimate should be redone, with the numbers of the then-current
predecessor, when any of the following holds.

1. **$V_2$ leaves enough unused rows.** The Processor and OpStack
   tables of $V_2$ are at least about 75k rows below the next power of two,
   for example after a change that reduces the cycles of the recursive
   verifier without reducing the padded height. Then the net cost of the
   estimate keeps the padded height, and the prover's gain decides.
2. **Sumcheck rounds become cheap in tasm.** An instruction that performs
   most of a sumcheck round, as idea I13 proposes for other inner loops,
   brings the cost of the GKR well below the 30k cycles estimated here. The
   change pays off in the recursive verifier when the GKR and the reduction
   together cost less than the savings plus half the unused rows of item 1.
3. **A reduction to univariate commitments without extra points exists.** A
   method that turns the multilinear evaluation claims into univariate ones
   without opening a column at 19 additional points, such as an obligation of
   idea I5 or a univariate variant of GKR, removes the 12k cycles of the
   reduction.
4. **The lookups grow.** A change that adds lookups, such as a new
   arithmetization of the Hash table (idea I12) or more U32 lookups, increases
   the number of auxiliary columns that GKR replaces, while the number of GKR
   layers grows only with the logarithm of the number of terms.
5. **The metrics change.** A change to the rules of this repository that gives
   prover time precedence over the maximal row count, or that measures a
   workload whose padded height the recursive verifier does not determine.
