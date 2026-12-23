# Univariate Relativity: Obligations About Committed Codewords

*Draft of 2026-12-22, second revision, after the driver's decisions of the same
day.* Sections [Soundness](#soundness) and [Zero-Knowledge](#zero-knowledge)
are sketches. Section [Open Items](#open-items) lists what is not settled.

## Source

- [TIP-0010, Univariate Relativity](https://github.com/TritonVM/triton-vm/blob/master/tips/tip-0010/tip-0010.md),
  status *draft*, created 2025-12-13. Row I5 of the table *Ideas* of
  `AUTORESEARCH.md` records it.

The TIP describes a mechanism and two applications. In the mechanism, a program
writes statements about committed polynomials to an output stream, and the
low-degree test of the proof of that program certifies them. The TIP calls these
statements claims. This specification calls them *evaluation obligations*,
since in Triton VM a claim is the statement of a whole proof: the version of the
proof system, the program, the input and the output. In the
applications, the recursive verifier hands its cryptographic work to such
obligations, and the evaluation of the AIR is proven by a separate polynomial IOP.
This specification states the mechanism. Section
[Applications](#applications) explains why the first application cannot work in
a chain of recursive proofs, which is the workload of `AUTORESEARCH.md`, and
why neither application is part of this change.

## Decisions

The driver decided the following on 2026-12-22.

1. Evaluation obligations are written with a dedicated instruction, `write_pcs`.
2. An evaluation obligation gives one list of values per committed codeword, one
   value for each of its points.
3. An evaluation obligation on the domain $D$ of the proof, with a degree bound
   STIR's first round can absorb, is batched with the DEEP word directly. Any
   other evaluation obligation goes through a STIR round first. Evaluation
   obligations can therefore be about codewords on any domain.
4. The change is the mechanism alone. Allowance A6, granted in section
   [Allowance](#allowance), covers its cost. The gains come from a later change,
   an IOP for the evaluation of the AIR, which is a separate idea, to be taken
   up after this change is merged.
5. `NonDeterminism` gains, for each obligation, the coefficients of its
   polynomial, a description of its domain, and the list of its points.
6. The harness change belongs to this change. The report measures the
   predecessor and the candidate on the same new workload, so that the
   performance numbers compare like for like, allowance A6 notwithstanding.

The driver decided the following on 2026-12-23.

7. The leaf of an obligation's Merkle tree is always the hash of a row, also
   for one codeword.
8. An obligation can be about a tuple of codewords on one domain, under one
   root, with one row per point of the domain. All codewords of the tuple
   share the points, with one value per codeword and point.
9. An obligation round does not fold. The prover commits on $D$ to the
   evaluation of the quotient's polynomial itself, and the verifier reads one
   row per query. An obligation whose quotient's degree bound exceeds $d_y$ is
   unsupported.

## Notation

This specification uses the notation of the chapters
[Soundness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/soundness.md)
and
[STIR Soundness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/stir-soundness.md).

| Symbol | Meaning |
| :--- | :--- |
| $\mathbb{F}$, $\mathbb{E}$ | The base field and its extension of degree 3 |
| $N$, $D$, $\rho$ | The trace length, the domain of the committed words (a coset of order $8N$ with offset 7), and the rate $1/4$ |
| $\mu, \nu, \gamma$ | The indeterminates of round 4, which batch the DEEP quotients |
| $y$ | The batched DEEP word, which STIR tests |
| $\mathsf{k}$ | The folding factor of STIR, 8 |
| $\mathrm{Quotient}$, $\mathrm{DegCor}$ | The operators of the [STIR paper](https://eprint.iacr.org/2024/390), Definitions 4.2 and 4.12 |
| $V_2$ | The two-to-one recursive verifier of the workload |

Symbols that this specification introduces are defined where they first occur.

## The Change

### Obligations

An *obligation* is a statement about Reed–Solomon codewords that a low-degree
test still has to decide: that committed functions
$u_0, \ldots, u_{c-1} : L \to \mathbb{E}$ agree, on one common set of points of
$L$ that is large enough, with the evaluations of polynomials of degree less
than a bound $d$. Here $L = o \cdot \langle \omega_L \rangle$ is a coset of a
subgroup of $\mathbb{F}^\times$ of order a power of 2, and $c \geqslant 1$ is
the obligation's *width*. The functions are committed through one Merkle tree:
leaf $r$ is the Tip5 hash of the row $(u_l(o \cdot \omega_L^r))_l$. An
*evaluation obligation* states in addition that these polynomials take
prescribed values at prescribed points. No AIR applies to an obligation. Every
proof of Triton VM ends round 4 with an obligation, that the batched DEEP word
$y$ is close to the code, and STIR decides it in the same proof. This
specification adds evaluation obligations that a program writes.

An evaluation obligation is a tuple

$$ \mathsf{C} = \bigl(\mathsf{root}, o, \log_2 |L|, d, c, (x_i)_{i < m}, (v_{i,l})_{i < m, l < c}\bigr) , $$

with a Merkle root, the domain's offset and length, a degree bound $d$ with
$d \leqslant |L|/2$, the width $c$, and $1 \leqslant m \leqslant d - 2$ distinct points
$x_i \in \mathbb{E} \setminus L$ with the values $v_{i,l} \in \mathbb{E}$
prescribed there. It states that the functions under $\mathsf{root}$ agree on a
common set with the evaluations of polynomials $P_l$ of degree less than $d$
with $P_l(x_i) = v_{i,l}$.
Section [Soundness](#soundness) makes "close" precise. The bound
$d \leqslant |L|/2$ is the TIP's.

### The Instruction `write_pcs`

`write_pcs` $n$, for $n \in \{1, \ldots, 5\}$, behaves like `write_io` $n$ on the
stack: it writes $\mathtt{st0}, \ldots, \mathtt{st}(n{-}1)$ to a stream and
removes them from the stack. Its stream is the *obligation stream*, separate from
standard output. The opcode is new, and its bits follow the opcode encoding for
an instruction with an argument that shrinks the stack. No existing instruction
changes.

The struct `Claim` gets a new field `obligations`, a list of evaluation
obligations. The obligation stream of the run must equal the encoding of this list with
`BFieldCodec`, without its first element (see section
[Found During Implementation](#found-during-implementation)). The Processor Table gets one auxiliary column,
`ObligationStreamEvalArg`, an evaluation argument with a new challenge, built like
`OutputTableEvalArg`: it starts at the default initial value, absorbs the
written elements on every `write_pcs` row, stays unchanged on every other row,
and its terminal constraint compares it with the evaluation of the encoded list.
`write_pcs` joins the instruction group of `write_io` for its stack constraints.

A program that never executes `write_pcs` has an empty list.

### The Proof of a Program That Writes Obligations

Let $\mathsf{C}^{(1)}, \ldots, \mathsf{C}^{(L)}$ be the evaluation
obligations of the claim. An obligation is *direct* if its domain is $D$ and its
degree bound satisfies $d - m \leqslant d_y$, where $d_y$ is the degree bound of
the DEEP word $y$. Rounds 1 to 4 of the chapter Soundness stay as they are.

For an obligation with the functions $u_l$, let
$q_l := \mathrm{Quotient}(u_l, \{x_i\}, \{v_{i,l}\})$ on $L$. Each $q_l$ has
degree less than $d - m$ if the obligation holds. A challenge $\tau$ combines
the columns of an obligation into one word $\sum_l \tau^l q_l$.

**Direct obligations.** The verifier samples $\theta_D, \psi_D, \tau_D \in \mathbb{E}$
after round 4. For each direct obligation, the word
$\mathrm{DegCor}(d_y, \psi_D, \sum_l \tau_D^l q_l, d - m)$ on $D$ has degree less
than $d_y$ if the obligation holds. The word $h_D$ is the sum of these words with
the powers of $\theta_D$ as weights, in the order of the obligations. No
codeword is committed for $h_D$: the verifier computes it from the rows of the
obligations wherever it needs it.

**Other obligations.** Between round 4 and STIR, the IOP gets one
*obligation round* for each obligation that is not direct, in the order of the
obligations. The obligation round of an obligation $\mathsf{C}$ with domain $L$
works as follows. Let $B := d - m$.

1. **Combination.** The verifier samples $\tau \in \mathbb{E}$, and
   $f := \sum_l \tau^l q_l$ on $L$.
2. **Commitment.** The prover commits to the evaluation $g$ on $D$ of the
   polynomial $\hat{f}$ behind $f$, of degree less than $B$.
3. **Out-of-domain values.** The verifier samples $\mathsf{s}$ points of
   $\mathbb{E}$. The prover sends the values of $g$ at them.
4. **Queries.** The verifier samples $t_L$ points of $L$. At each point $w$, it
   opens the row $(u_l(w))_l$, authenticates it against the obligation's root,
   and computes $f(w)$.
5. **The word of the round.** As in a full round of STIR, the round's word on
   $D$ is $h := \mathrm{DegCor}(d_y, \psi, \mathrm{Quotient}(g, G, \mathsf{Ans}), B - |G|)$,
   where $G$ collects the out-of-domain points and the queries, $\mathsf{Ans}$
   their values, and $\psi$ is a new challenge.

The round is a full round of STIR with folding factor 1. It needs
$B \leqslant d_y$, so that $\mathsf{RS}[D, B]$ is a subcode of the code that STIR
tests; the verifier rejects any other obligation as unsupported.

After the last obligation round, the verifier samples $\xi \in \mathbb{E}$, and STIR
tests

$$ y' := y + \sum_{b} \xi^{b+1} h_b $$

instead of $y$, where $h_0 := h_D$ and $h_b$, for $b \geqslant 1$, is the word
of obligation round $b$. The first STIR round computes $y'(x)$ at each query point
$x \in D$, so the verifier also opens every $g_b$ there, and the row of every
direct obligation.

**The obligation's domain.** Since $g$ lives on $D$, the domain $L$ of an
obligation that is not direct need not equal $D$ or any domain of STIR. The
queried points of $L$ become points of the quotient of $g$, so $L$ and $D$ must
be disjoint, the condition that lets STIR omit its fill oracle (STIR paper,
Remark 5.3). The verifier makes them disjoint by *relabeling*: it reads the
committed codewords as codewords on $o' \langle \omega_L \rangle$, the value
at index $i$ as a value at $o' \omega_L^i$ instead of $o \omega_L^i$. With
$\rho := o'/o$, the polynomial of a column becomes $P'(X) := P(X/\rho)$, the
obligation's points become $\rho x_i$ and its values stay. The relabeled
obligation holds if and only if the original does, at the same radius, and the
root is the same, so relabeling is free. The verifier relabels a direct
obligation to $o_D$ and every other one to $1$; $\langle \omega_L \rangle$
and $D$ are disjoint because 7 generates $\mathbb{F}^\times$. An obligation is
therefore direct if $|L| = |D|$ and $d - m \leqslant d_y$, whatever its offset.

**A program without obligations** has no obligation round, $h_D = 0$, and $y' = y$. Its proof
differs from today's only by the new auxiliary column and the encoding of the
claim.

**The prover's input.** For each obligation, `NonDeterminism` holds the
coefficients of its polynomials, one list per column, a description of its
domain $L$, and its points $x_i$. From these the prover computes the functions
on $L$, their Merkle tree, and the values $v_{i,l}$.

### tasm-lib

`StarkVerify` absorbs the claim, including the new field, and gets the obligation
rounds, so that the recursive verifier accepts exactly the proofs that the
Rust verifier accepts. For a proof without obligations, the obligation rounds are empty.
The new column adds one term to the evaluation of the AIR and one column to the
opened auxiliary rows.

## Applications

Neither application is part of this change. They show what the mechanism is
for and where it stops.

**Deferring the low-degree test of inner proofs.** $V_2$ would check the
quotient equation of an inner proof and write an obligation about its batched DEEP
word, committed as one codeword, instead of running its STIR. In profile 8 of the
report of idea I14, STIR takes 146,424 of the 259,071 OpStack rows of one
verification, or 56.5 %. In a chain of recursive proofs, however, this does not
terminate. Let $\pi_j$ be the proof at step $j$, whose program wrote an obligation
about the DEEP word of $\pi_{j-1}$. Only $\pi_j$'s low-degree test certifies these
obligations. If $V_2$ at step $j + 1$ skips that test too, it must write them
again, and its prover needs the DEEP word of $\pi_{j-1}$. By induction, the prover
at step $j$ needs the DEEP words of all earlier proofs, and the verifier the
checks that tie each of them to its proof. The TIP's footnote 1
excludes such obligations across several proofs.

**Proving a sub-computation with fresh commitments.** The prover commits to the
codewords of a separate IOP, for instance one for the evaluation of the AIR, and
$V_2$ writes obligations about them. The outer proof certifies these obligations, so they
do not propagate. In profile 8, the evaluation of the AIR takes 47,555
Processor rows and 73,475 OpStack rows per verification. Without it in both
verifications of $V_2$, the computed maximal row count is about 411,544 instead
of 518,183. The memory-deltas of idea I6 use the mechanism in the same way.

## Allowance

Row of section *Allowances* of `AUTORESEARCH.md`, as the driver granted it on
2026-12-22. Allowance A5 covers the loss of the conjectured security level from
the new auxiliary column:

| ID | Qualitative improvement | Rule relaxed | Limit | Granted |
| :--- | :--- | :--- | :--- | :--- |
| A6 | Relative access to polynomial commitments (TIP-0010): the instruction `write_pcs`, whose obligations the low-degree test of the program's proof certifies | The change improves performance ([Performance](#2-performance)), for all metrics | Only degradations caused by the instruction, its evaluation argument and the new field of the claim, as the comparison report shows | 2026-12-22, by the driver, in the fork |

The workload writes no obligations, so these are its only costs: one auxiliary column
of the 94, a few constraints, the absorption of an empty list, and the
corresponding rows of `StarkVerify`.

## The Harness

At the driver's request, the workload changes: $V_2$ verifies two different
claims, not two copies of one. The harness builds two chains, from base inputs
$n$ and $n - 1$ of `FIBONACCI_SEQUENCE`, both of padded height $2^{20}$. Let $j$
be the smallest index at which both chains have reached their fixed point. The
workload is $V_2$ on $(\mathsf{claim}_j, \pi_j)$ and
$(\mathsf{claim}'_j, \pi'_j)$. Section *Metrics* of `AUTORESEARCH.md` changes
with it, and the predecessor is measured on the new workload.

## Soundness

*Sketch.*

**The relation.** The proof attests that the VM runs the program on the input
to the output and the obligation stream **and** that every obligation holds. The
obligations are part of the claim, so they are fixed before round 1, and every challenge
comes after their roots.

**Programs without obligations**, including the workload. The only change is one
auxiliary column and its constraints. This raises the degree of round 4's curve
over the trace columns from 484 to 485, and the degree of round 2's curve by the
number of new constraints. Allowance A5 permits losses from univariate batching,
and for idea I14 it covered seven new columns, which cost 0.021 bits. In the
exponential form of the conjecture, where the degree enters as a factor, one
column costs $\log_2(485/484) \approx 0.003$ bits of round 4's term. Round 2's
term lies more than 24 bits below $\varepsilon_\mathsf{IOP}$ and does not
matter. The code of the chapter computes the exact loss. The proven security
level does not change, since its query terms do not depend on the number of
columns.

**Direct obligations.** Their quotients join the batch of round 4 as further
DEEP quotients, the way the quotients of the trace columns do. The error terms
are those of round 4 in the chapter Soundness: the DEEP lemma (STIR paper,
Lemma 4.4) for each point $x_i \notin D$, and the degree correction (Lemma 4.13).
The batching curve gains one degree per direct obligation.

**Obligations that are not direct.** Each obligation round is a full round of
STIR with folding factor 1, on a word that the verifier computes from the
obligation's rows. Its error has the terms of a STIR round, by the STIR paper,
Lemma 5.4: the combination of the columns, out-of-domain sampling, and queries.
The combination is a curve of degree $c - 1$ and costs nothing for $c = 1$. The
chapter Obligation Soundness of triton-vm gives the terms. Batching the words
$h_b$ into $y'$ adds one more curve, of degree equal to the number of rounds. The number of
queries $t_L$ and of out-of-domain points $\mathsf{s}$ is chosen per round for
the security level, as `StirParameters::try_into_stir` does for the other
rounds.

**The meaning of an obligation beyond unique decoding.** In the proven regime, the
radius exceeds the unique-decoding radius. The extractor then yields, for each
obligation, one polynomial within the radius that takes all prescribed values.
Other polynomials within the radius may exist. An obligation determines a single
polynomial only if its points are sampled after its root is fixed, as the
out-of-domain point of round 3 is.

The proof system does not require this. A program may take the points of an
obligation from any source: its own Fiat-Shamir sponge, its input, or
`NonDeterminism`. This keeps the instruction usable for constructions this
specification does not foresee, and it lets a program write obligations that
determine no single polynomial. Whether a construction that uses obligations is
sound is a question about that construction, and its author must answer it. The
proof guarantees only what the obligation states: some polynomial within the
radius of the committed function takes the prescribed values.

## Zero-Knowledge

The proof opens the rows of each obligation at $t_L$ points of its domain and
reveals the obligation's values. A function opened by more than one proof is opened at
the points of all of them. Its trace randomizers must cover all openings and
prescribed values together, by the counting argument of the chapter
[Zero-Knowledge](https://github.com/TritonVM/triton-vm/blob/master/specification/src/zero-knowledge.md).
The words $g_b$ are the prover's own and reveal values of combinations of the
obligation's polynomials, which need their own randomization, as the folded
words of STIR do.

## Where the Source Did Not Match Triton VM

- **Instruction.** The TIP prefers repurposing `write_io`. The driver chose the
  dedicated instruction `write_pcs`, which keeps standard output and obligations
  apart.
- **Subgroup or coset.** The TIP's codewords live on subgroups. Here they live
  on any coset of a subgroup of order a power of 2, including subgroups.
- **The codeword itself.** The TIP adds both the committed codeword and its
  quotient to the low-degree test. The quotient suffices: if
  $(u - v)/(X - x)$ is close to a polynomial $Q$ of degree less than $d - 1$,
  then $u$ is close to $(X - x) Q + v$.
- **STIR rounds.** The TIP proposes adding its claims to selected rounds of STIR,
  which ties their domain to the domain of that round. Here each obligation
  that is not direct gets a STIR round of its own, whose committed word lives
  on $D$.
- **Multiple hops.** Footnote 1 excludes them. Section
  [Applications](#applications) shows that the recursive verifier needs them.

## Found During Implementation

- **The obligation stream.** It is the encoding of the list without its first
  element, the number of obligations: the obligations' encodings, each preceded
  by its length. The encoding of the empty list is one element, its length 0,
  but a program that never executes `write_pcs` writes no element. The stream
  is also one contiguous part of the claim's field, which the recursive
  verifier absorbs into the evaluation argument without a loop.
- **One round per obligation.** The draft grouped the obligations that are not
  direct by domain, one obligation round per group. The implementation gives
  each such obligation a round of its own. This costs more only when several
  obligations share a domain, and it spares the recursive verifier a search
  for the group of each obligation.
- **No folding.** The draft folded the quotient of an obligation by
  $\mathsf{k}$ before committing to it on $D$, as a full round of STIR does.
  Folding only lowers the degree, and the round only has to move the quotient
  from $L$ to $D$. Without it, each query reads one row instead of
  $\mathsf{k}$, and the round's degree bound is $B = d - m$ itself. The
  condition $B \leqslant d_y$ replaces $B/\mathsf{k} \leqslant d_y$, so an
  obligation of degree between $d_y$ and $\mathsf{k} d_y$ is now unsupported;
  a larger $d_y$, by padding, would admit it. The degree correction of the
  round's word costs $(d_y - B + t + \mathsf{s}) \varepsilon_\mathsf{fw}$, so an
  obligation with $B$ close to $d_y$ costs little; with folding, the term was
  at least about $(1 - 1/\mathsf{k}) d_y \varepsilon_\mathsf{fw}$.
- **Overlapping domains.** Without folding, the queried points of $L$ themselves
  become points of the quotient of $g$, so $L$ and $D$ must be disjoint, where
  folding needed only $L^\mathsf{k}$ and $D$ disjoint. Two cosets with the same
  offset meet if one length divides the other, so an obligation about codewords
  on the domain of another proof of Triton VM was unsupported. The driver
  proposed relabeling (paragraph *The obligation's domain*
  above), which removes the condition: every obligation of the right length is
  direct, and every other one is decided on a subgroup.
- **The combination of the columns.** The columns of an obligation are combined
  with the powers of a challenge $\tau$ of their own, before degree correction,
  and the obligations of the direct batch with the powers of $\theta_D$. With
  one challenge for all columns of all direct obligations, the proof would have
  needed the degree-correction lemma (STIR paper, Lemma 4.13) for tuples of
  words with a common agreement set. With $\tau$, the proof applies correlated
  agreement to the columns and then the argument for one word. An obligation
  round samples only $\tau$: with no folding and $B = d - m$, a weight and a
  degree correction there would change nothing.
- **Parameters of an obligation round.** The round makes as many queries as
  `StirParameters::num_in_domain_queries` gives for the expansion factor
  $2^{\lfloor \log_2(|L|/B) \rfloor}$, and as many out-of-domain points as
  `StirParameters::num_ood_queries` gives for $g$ on $D$. The proof cannot
  decide an obligation whose bound $B$ is not larger than the number of queries
  and out-of-domain points together, since the quotient of $g$ would leave no
  degree; the prover and the verifier reject such an obligation as
  unsupported.
- **Well-formedness.** An obligation also needs fewer points than its degree
  bound by at least 2, $m \leqslant d - 2$, so that the code of its quotients is
  more than the code of constants, for which the soundness bound of combining
  columns is not defined, distinct
  points, since repeated points made the Rust verifier panic, and exactly $c m$
  values.
- **FRI.** The soundness argument batches into the code that the low-degree
  test tests, and the implemented FRI tests a larger code. With FRI, prover and
  verifier treat every obligation as unsupported.
- **Columns.** Degree lowering adds one main and one auxiliary column on top of
  the new auxiliary column: 385 main and 96 auxiliary columns, 7 more weighted
  columns, not 3.
- **Leaves.** The leaf of a tree is the hash of a row, also for width 1 and for
  the words $g$. Hashing overwrites the sponge, which the recursive verifier
  needs for the transcript in the middle of an obligation round. So it records
  the rows that the rounds read and authenticates them after the last
  challenge, with the openings at the first-round queries.
- **Domain length.** $|L| \leqslant 2^{31}$, so that the node indices of a tree
  over $L$ are below $2^{32}$, as `merkle_step` requires.
- **Queries.** The queries of an obligation round are deduplicated in order of
  first occurrence, as in the recursive STIR verifier, so that neither
  verifier sorts them.
- **Number of obligations.** A claim has at most $2^{16}$ obligations. The
  recursive verifier keeps per-obligation state in tables of fixed size, and a
  larger claim would overwrite one with another.
- **Size of the proof.** The recursive verifier reads proof items of fewer than
  $2^{22}$ words and proofs of fewer than $2^{26}$. The plan bounds the words
  of each obligation's items and rejects a claim as unsupported unless each
  bound is below $2^{22}$ and their sum at most $2^{25}$, so that both
  verifiers accept the same proofs.
- **Challenges outside the base field.** At the driver's request (2026-12-23),
  this change removes every completeness error and every disagreement of the
  two verifiers, including those of the protocol without obligations. Both
  verifiers sample $\alpha$ until $\alpha^4 \notin \mathbb{F}$, and the
  folding, out-of-domain and degree-correction challenges of STIR and the
  out-of-domain points of the obligation rounds until they lie outside
  $\mathbb{F}$, distinct. Every domain lies in $\mathbb{F}$, so no division
  by the distance of a challenge from a domain point fails, and neither
  verifier panics. The recursive verifier also squeezes its point $\gamma$
  until $\gamma^\mathsf{k} \notin \mathbb{F}$ and $\gamma$ is no
  out-of-domain point. Every bound for uniform challenges grows by a factor of
  at most $1 + 2^{-116}$. The Rust verifier rejects $\log_2 N < 8$, as the
  recursive verifier did already. Both verifiers check that an obligation's
  points are distinct where the recursive verifier computes the barycentric
  weights, and both authenticate the rows of the obligation rounds after the
  last challenge, so they report the same error in every case. The ground rules
  now state the soundness clause of agreement up to proofs that differ in the
  digests of authentication structures, which the recursive verifier reads
  from `NonDeterminism`.
- **Instruction order.** `WritePcs` is the last variant of `AnInstruction`. In
  the middle, it shifted the derived `Hash` of the later variants, and with it
  the fingerprints of tasm-lib's signed-off snippets.
- **The recursive verifier.** `ObligationRounds` evaluates each quotient in
  barycentric form, $\sum_i w_i (U - V_i)/(x - x_i)$, where $U$ and $V_i$
  combine a row and the prescribed values with the powers of $\tau$ by Horner's
  rule. This equals the Rust verifier's quotient and needs no interpolation. It
  reads the numbers of queries and out-of-domain points from tables computed by
  the Rust functions. A proof without obligations costs it a few instructions
  per query.

## Expected Effect on the Metrics

The workload writes no obligations. Each metric changes only through the new
auxiliary column, the new constraints and the absorption of the new field of the
claim.

- **Time and memory.** One new auxiliary column, and with degree lowering one
  more main and one more auxiliary column: 7 of 666 weighted columns (a main
  column counting 1, an auxiliary one 3), or 1.05 %.
  This is an estimate from column counts. It is below the noise margins of 3 %
  for time but close to that of 1 % for memory.
- **Maximal row count.** `StarkVerify` evaluates a few more constraints and
  reads one more auxiliary column per opened row. With 84 queries and two
  verifications, this adds a few hundred rows to the OpStack Table, the
  bottleneck, of 518,183.
- **Proof size.** One more main and two more auxiliary columns per opened row:
  7 words for each of 84 rows, plus 18 for the two out-of-domain rows, about
  5 KB of 757,568 bytes.

Every metric is therefore neutral or degrades slightly. Allowance A6 covers
these degradations.

## Open Items

1. The number of new constraints, and with it the exact loss of the conjectured
   security level, from the soundness code.
2. The number of queries and out-of-domain points of the obligation rounds.
