# Univariate Relativity: Claims About Committed Codewords

*Draft of 2026-12-22, for the driver's comments.* Sections
[Soundness](#soundness) and [Zero-Knowledge](#zero-knowledge) are sketches.
Section [Decisions for the Driver](#decisions-for-the-driver) lists the open
choices that the rest of the specification depends on.

## Source

- [TIP-0010, Univariate Relativity](https://github.com/TritonVM/triton-vm/blob/master/tips/tip-0010/tip-0010.md),
  status *draft*, created 2025-12-13. Row I5 of the table *Ideas* of
  `AUTORESEARCH.md` records it.

The TIP describes a mechanism and two applications. In the mechanism, a program
writes *claims* about committed polynomials to an output stream, and the
low-degree test of the proof of that program certifies them. In the
applications, the recursive verifier hands its cryptographic work to such
claims, and the evaluation of the AIR is proven by a separate polynomial IOP.
This specification states the mechanism precisely. It then shows that the first
application cannot work in a chain of recursive proofs, which is the workload of
`AUTORESEARCH.md`, and states what the second would gain.

## Notation

This specification uses the notation of the chapter
[Soundness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/soundness.md).

| Symbol | Meaning |
| :--- | :--- |
| $\mathbb{F}$, $\mathbb{E}$ | The base field and its extension of degree 3 |
| $N$, $D$, $\rho$ | The trace length, the domain of the committed words, a coset of order $8N$ with offset 7, and the rate $1/4$ |
| $\alpha$ | The out-of-domain point of round 3 |
| $\mu, \nu, \gamma$ | The indeterminates of round 4, which batch the DEEP quotients |
| $y$ | The batched DEEP word, which the low-degree test tests |
| $t$ | The number of first-round queries, 84 |
| $V_2$ | The two-to-one recursive verifier of the workload |

Symbols that this specification introduces are defined where they first occur.

## The Change

### Relative Claims

A *committed table* is a matrix with $|D|$ rows and $w \geqslant 1$ columns,
whose entries all lie in $\mathbb{F}$ or all lie in $\mathbb{E}$, together with
the Merkle tree over its rows. Row $r$ belongs to the point $7 \cdot \omega^r$ of
$D$, where $\omega$ generates the subgroup of order $|D|$, and its leaf is the
Tip5 hash of the row's coefficients in base-field representation. This is how
Triton VM commits its main, auxiliary and quotient tables today. Write $u_c$ for
column $c$, read as a function $D \to \mathbb{E}$.

A *relative claim* is a tuple

$$ \mathsf{C} = (\mathsf{root}, \log_2 |D|, \mathsf{field}, w, d, (x_i)_{i < m}, (v_{i,c})_{i < m, c < w}) , $$

with a Merkle root, the length of the domain, the field of the entries, the
width, a degree bound $d \leqslant \rho |D|$, $m \geqslant 1$ points
$x_i \in \mathbb{E} \setminus D$, and values $v_{i,c} \in \mathbb{E}$. It states
that the table under $\mathsf{root}$ is close to a table whose columns are
evaluations of polynomials $P_c$ of degree less than $d$ with $P_c(x_i) = v_{i,c}$
for all $i$ and $c$. Section [Soundness](#soundness) makes "close" precise.

The domain of every claim is the domain $D$ of the proof that certifies it. A
claim whose $\log_2 |D|$ differs from that of the proof is rejected.

### Where Claims Come From

A program emits claims through the instruction `write_io`, after its ordinary
output. The struct `Claim` gets a new field `relative_claims`, a list of
relative claims, and the standard output of the run must equal
`output` followed by the encoding of `relative_claims`. The Processor Table's
evaluation argument for standard output runs over this concatenation, so the AIR
does not change and no instruction changes. A program that emits no claims has
an empty list and the same output as today.

The program decides which claims it writes, so every claim is the output of a
computation that the proof attests. The field `relative_claims` is part of the
claim, so the verifier chooses which suffix of the output it reads as claims, and
the Fiat-Shamir sponge absorbs it with the rest of the claim.

### The Proof of a Program That Emits Claims

Let $\mathsf{C}^{(1)}, \ldots, \mathsf{C}^{(L)}$ be the relative claims of the
claim. The IOP of the chapter Soundness changes in round 4 and in the query
round only.

**Round 4.** For each claim $\ell$, point $i$ and column $c$, define the DEEP
quotient

$$ q^{(\ell)}_{i,c}(X) := \frac{u^{(\ell)}_c(X) - v^{(\ell)}_{i,c}}{X - x^{(\ell)}_i} , $$

of degree less than $d_\ell - 1$ if the claim holds. If $d_\ell - 1$ is smaller
than the degree bound of $y$, the quotient is degree-corrected with the operator
$\mathrm{DegCor}$ of the [STIR paper](https://eprint.iacr.org/2024/390),
Definition 4.12, and one new challenge $\psi$, so that the low-degree test
enforces $d_\ell$ and not the larger bound of $y$. Number the corrected
quotients $\hat{q}_0, \hat{q}_1, \ldots$ in the order of $\ell$, then $i$,
then $c$. The verifier samples a new indeterminate $\xi \in \mathbb{E}$ with
$\mu, \nu, \gamma$, and the tested word becomes

$$ y' := y + \gamma^4 Y_4 , \qquad Y_4 := \sum_j \xi^j \hat{q}_j . $$

For a program without claims, $Y_4 = 0$ and $y' = y$, so neither the proof nor
the verifier changes, except for the encoding of the claim.

**Queries.** At each first-round query point $x \in D$, the verifier already
opens the rows of the main, auxiliary and quotient tables to compute $y(x)$. It
now also opens row $x$ of every claim's table, authenticates it against the
claim's root, and computes $Y_4(x)$ from it. The proof carries these rows and
their authentication structures.

**The prover's input.** The prover of the outer proof needs every claim's table,
its rows on $D$ and its Merkle tree. `Prover::prove` gets them as an additional
argument. The TIP leaves open who supplies them; here it is the caller, who must
have them from the proof or the computation that committed the table.

## Applications and the Workload

### Deferring the Low-Degree Test of Inner Proofs

The TIP's first application lets $V_2$ verify an inner proof $\pi$ without its
low-degree test. $V_2$ reads $\pi$'s three roots and its out-of-domain rows,
checks the quotient equation at $\alpha$, and emits claims that the three tables
take the out-of-domain values at $\alpha$ and $g\alpha$. The outer proof's
low-degree test certifies them. This removes from $V_2$ the STIR verification
and the authentication of the opened rows. In profile 8 of the report of idea
I14, the STIR verification alone takes 146,424 of the 259,071 OpStack rows of
one verification, or 56.5 %.

**In a chain of recursive proofs, this does not terminate.** Let $\pi_j$ be the
proof of $V_2$ at step $j$ of the chain, and suppose its program emitted claims
$\mathsf{C}_j$ about the tables of $\pi_{j-1}$. Only $\pi_j$'s low-degree test
certifies $\mathsf{C}_j$. If $V_2$ at step $j + 1$ skips that test as well, it
must emit $\mathsf{C}_j$ again, and the prover at step $j + 1$ needs the tables
of $\pi_{j-1}$. By induction, the prover at step $j$ needs the tables of all
earlier proofs. If $V_2$ runs $\pi_j$'s low-degree test instead, it does all the
work of today and, in addition, opens the tables of $\pi_{j-1}$ at $\pi_j$'s
queries.

The TIP's footnote 1 excludes claims that propagate across several proofs. The
workload's chain needs exactly that. Hash-based *accumulation* addresses it:
each step folds the incoming claims and the previous accumulator into one new
claim, at the cost of a few openings, and a single low-degree test at the end
decides the last accumulator.
[Bünz–Mishra–Nguyen–Wang, ePrint 2024/474](https://eprint.iacr.org/2024/474)
does this for a bounded number of steps, and
[Arc, ePrint 2024/1731](https://eprint.iacr.org/2024/1731) for an unbounded
number. Neither is in the scope of TIP-0010. The locators within these papers
are not checked yet.

### Proving a Sub-Computation with Fresh Commitments

The TIP's second application proves the evaluation of the AIR at $\alpha$, which
$V_2$ now computes instruction by instruction, with a separate polynomial IOP.
The prover of the outer proof commits to the tables of that IOP, and $V_2$
checks the IOP's identities at a random point and emits claims about these
tables. The tables are fresh at every step of the chain, and the outer proof
certifies them, so the claims do not propagate.

In profile 8, the evaluation of the AIR costs 47,555 Processor rows, 73,475
OpStack rows and 30,129 Ram rows per verification. Removing it from both
verifications of $V_2$, and ignoring the cost of checking the IOP, gives
computed heights of 411,544 Processor rows (from 506,654), 371,233 OpStack rows
(from 518,183) and 337,484 Ram rows (from 397,742). The maximal row count $H$
then falls from 518,183 to about 411,544, by about 20.6 %. The padded height
remains $2^{19}$, since $H > 2^{18} = 262{,}144$. Prover time and memory
therefore change only by the cost of the IOP's tables, which section
[Expected Effect on the Metrics](#expected-effect-on-the-metrics) estimates.

This application needs an IOP for the evaluation of a fixed arithmetic circuit,
the AIR's constraint circuit, whose inputs are the out-of-domain rows, the
challenges and $\alpha$. Its design is not part of this draft.

### Continuations

Idea I6 needs the mechanism with fresh commitments only. Each segment proof
commits a table of its memory-delta, and the merge program emits claims about
the two deltas and about the composed delta, at a point it samples. The composed
delta is committed in the merge proof, so every claim refers to a table of the
current proof or of the proofs it verifies directly.

## The Harness

At the driver's request, the workload changes: $V_2$ verifies two different
claims, not two copies of one. The harness builds two chains, from base inputs
$n$ and $n - 1$ of `FIBONACCI_SEQUENCE`, both of padded height $2^{20}$. Let $j$
be the smallest index at which both chains reach their fixed point. The workload
is $V_2$ on $(\mathsf{claim}_j, \pi_j)$ and $(\mathsf{claim}'_j, \pi'_j)$.

The change to the workload is part of this change. Section *Metrics* of
`AUTORESEARCH.md` defines the workload and changes with it, and the
predecessor is measured on the new workload. With identical copies, the claims
of the two inner proofs would coincide, and a prover that merges equal claims
would measure better than it should.

## Soundness

*Sketch.* The relation that the proof attests becomes: the VM runs the program
on the input to the output, followed by the encoded claims, **and** every claim
holds. The claims are part of the claim, so they are fixed before round 1, and
every challenge is sampled after their roots.

1. **Round 4** gains the curve $Y_4$, of degree one less than the number of
   corrected quotients, and the curve over $\gamma$ grows from degree 3 to
   degree 4. Allowance A5 covers losses from univariate batching that a change
   introduces. Whether it covers the degree of $Y_4$ must be decided (decision
   5). With fresh commitments the number of quotients is small. For the first
   application, two inner proofs would contribute about $2 \cdot 2 \cdot 478$
   quotients, and the curve degree of round 4 would grow from 484 to about
   2,400.
2. **Meaning of a claim beyond unique decoding.** In the proven regime the radius
   exceeds the unique-decoding radius. The extractor then yields, for each
   claim, one interleaved codeword within the radius that agrees with all
   $(x_i, v_{i,c})$. Other codewords within the radius may exist. A claim pins
   down a single polynomial only if its points are sampled after the root is
   fixed, as the out-of-domain point of round 3 is. The program that emits a
   claim is responsible for this. The two applications above sample their
   points after the roots.
3. **The degree correction.** The STIR paper's Definition 4.11, $\mathrm{Combine}$,
   batches degree-corrected words of different degrees, and its Lemma 4.13
   bounds the probability that the combination is close to the code while some
   word is not. Round 4 needs this bound as an additional term.

The chapters Soundness and STIR Soundness change in round 4 only. The
analysis of STIR does not change, because it starts from the word $y'$.

## Zero-Knowledge

The outer proof opens each claim's table at its $t$ query points, and reveals
the claim's values $v_{i,c}$ in its claim. A table that is opened by more than
one proof, such as a delta table of I6, is opened at the queries of all of
them. Its trace randomizers must cover the total number of openings and claimed
values, by the counting argument of the chapter
[Zero-Knowledge](https://github.com/TritonVM/triton-vm/blob/master/specification/src/zero-knowledge.md).
With fresh commitments, the outer proof is the only one that opens the table.

## Where the Source Did Not Match Triton VM

- **Subgroup or coset.** The TIP's codewords live on the subgroup of order $n$.
  Triton VM commits on the coset $D$ with offset 7, which is disjoint from the
  trace domain. Claims use $D$.
- **One codeword or a table.** The TIP's root commits to one codeword. Triton VM
  commits tables, one row per leaf. A claim here covers all $w$ columns of a
  table.
- **Rate.** The TIP requires $d \leqslant n/2$. Here $d \leqslant \rho |D| = |D|/4$,
  the degree bound of the code that the low-degree test checks.
- **The codeword itself.** The TIP adds both the committed codeword and its
  quotient to the low-degree test. The quotient suffices: if
  $(u - v)/(X - x)$ is close to a polynomial $Q$ of degree less than $d - 1$,
  then $u$ is close to $(X - x) Q + v$, which has degree less than $d$. Triton VM
  batches only quotients already.
- **STIR rounds.** The TIP proposes adding claims to selected rounds of STIR.
  Here claims enter round 4 only, before STIR, which requires their domain to be
  $D$. A claim on a smaller domain would need the domain $L_i$ of some STIR round,
  that is, length $|D|/2^i$ and offset $7^{3^i}$. No planned application needs
  this.
- **Multiple hops.** Footnote 1 excludes them, and section
  [Deferring the Low-Degree Test of Inner Proofs](#deferring-the-low-degree-test-of-inner-proofs)
  shows that the recursive verifier needs them.

## Expected Effect on the Metrics

- **The mechanism alone** changes no metric: with no claims, $y' = y$, and the
  only difference is the encoding of the claim. Every metric is then neutral,
  and section *When a Change Improves a Metric* of `AUTORESEARCH.md` does not
  count that as an improvement. Passing rule 2 needs either an application or
  an allowance (decision 4).
- **With the evaluation of the AIR proven by an IOP**, $H$ falls by about 20 %,
  as computed above, and the padded height stays $2^{19}$. The prover commits
  to the IOP's tables on $D$, with $|D| = 2^{22}$. Each costs about as much as
  one main column of the trace, of which there are 384. A handful of such
  columns costs well under the noise margin of 3 % in time and 1 % in memory.
  This is an estimate from column counts, not a measurement. The verifier gains
  the IOP's checks and the opening of the IOP's tables at $t$ points, to be
  counted against the 20 %.
- **Deferring inner low-degree tests** would remove the largest part of $V_2$,
  but needs accumulation (see above).

## Decisions for the Driver

1. **Output channel.** Claims as a suffix of standard output, marked by the field
   `relative_claims` of `Claim`, with no AIR change (this draft). Alternatively, a
   new instruction `write_pcs` with its own evaluation argument, which costs one
   auxiliary column and a new instruction.
2. **Claim format.** One value per column and point (this draft). Alternatively,
   one value per point for a combination of the columns with the powers of one
   indeterminate that the program samples. That gives shorter claims and fewer
   quotients, at the price of a second batching step.
3. **Domains.** Claims on $D$ only (this draft), or also on the domains of later
   STIR rounds.
4. **Scope of the measured change.** (a) The mechanism and the IOP for the
   evaluation of the AIR, which gives a measurable gain in $H$ and needs that IOP
   designed. (b) The mechanism alone, with a new allowance like A2 for
   "relative access to polynomial commitments". (c) Accumulation first, as a new
   idea, since it is what the recursive verifier needs to drop its low-degree
   tests.
5. **Allowance A5** for the curve $Y_4$, or a separate limit.
