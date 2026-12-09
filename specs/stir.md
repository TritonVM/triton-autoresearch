# STIR as the Low-Degree Test

## Source

- Implementation: `triton-vm` commit `553da899`, "feat!: Add STIR as an
  alternative low-degree test", by Jan Ferdinand Sauer. It was never merged.
  Rebased onto `master`, it is commit `0eea5a08` of the branch
  `autoresearch/stir`.
- Paper: file `ideas/stir.pdf`. G. Arnon, A. Chiesa, G. Fenzi, E. Yogev,
  [STIR: Reed–Solomon Proximity Testing with Fewer Queries](https://eprint.iacr.org/2024/390),
  IACR ePrint 2024/390, version of 27 January 2025, called *the STIR paper*
  below. This specification relies on the following parts of it:
  - Construction 5.2, the protocol, and Remark 5.3, on the domains;
  - Lemma 5.4 and Claim 5.5, its round-by-round soundness;
  - Definitions 4.2, 4.7 and 4.8, the operators Quotient, PolyFold and Fold;
  - Lemma 4.5, the number of out-of-domain points;
  - Theorem 4.1, the proven bound for curves.

Row I2 of the table *Ideas* of `AUTORESEARCH.md` states that the change
brings the existing implementation into a mergeable state and does not
reimplement STIR. This specification therefore describes the protocol as
implemented. It records every change made to `553da899` and the reason for
each.

## Notation

This specification uses the notation of the chapters
[Soundness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/soundness.md)
and STIR Soundness (`triton-vm:specification/src/stir-soundness.md`, added by
this change), which define every symbol below.

| Symbol | Meaning |
| :--- | :--- |
| $\mathbb{F} \subset \mathbb{E}$ | The base field, with $p = 2^{64} - 2^{32} + 1$ elements, and its extension of degree 3; $\xi$ generates $\mathbb{E}$ over $\mathbb{F}$. Polynomials are written in the indeterminate $X$ |
| $N$ | The padded height of the trace, which the chapter Soundness calls the trace length |
| $D$ | The domain of the committed words. For $N \geqslant 2^9$, $\vert D \vert = 8N$: the trace with its randomizers has $2N$ rows, and $\rho \vert D \vert = 2N$ |
| $\rho$ | The rate, $1/4$ |
| $y$ | The batched DEEP word on $D$, the input of the low-degree test |
| $\mathsf{k}$ | The folding factor of STIR |
| $M$ | The number of full rounds of STIR, numbered $1$ to $M$; a final round follows them |
| $L_i$ | The domain of full round $i$, with $\vert L_i \vert = \vert D \vert / 2^i$, and $L_0 = D$ |
| $L^\mathsf{k}$ | The set $\{x^\mathsf{k} : x \in L\}$, of $\vert L \vert / \mathsf{k}$ points for the domains of this specification |
| $v_i$, $\rho_i$ | The word that the prover commits to in full round $i$, on $L_i$, and the rate of its code; $v_0$ is the first word, which should equal $y$ |
| $t_{i-1}$ | The number of queries of full round $i$, made to the word of round $i - 1$ |
| $t_M$ | The number of queries of the final round |
| $\mathsf{s}_i$ | The number of out-of-domain points of full round $i$ |
| $G_i$, $\psi_i$ | The quotient set and the degree-correction challenge of full round $i$, which the next paragraph defines |
| $H_q$ | The $q$-ary entropy function, for $q = \vert \mathbb{E} \vert$ |
| $\lambda$ | The security level, $-\log_2 \varepsilon_\mathsf{IOP}$ at $N = 2^{28}$, one value per regime |

In full round $i$, the verifier samples $t_{i-1}$ points of
$L_{i-1}^\mathsf{k}$ and $\mathsf{s}_i$ out-of-domain points of $\mathbb{E}$.
The *quotient set* $G_i$ of the round consists of these points, without
repetitions; so $\vert G_i \vert \leqslant t_{i-1} + \mathsf{s}_i$. The word
$v_i$ of round $i$ has $d_i = \rho \vert D \vert / \mathsf{k}^i$
coefficients. Its quotient by $G_i$ has $d_i - \vert G_i \vert$. The
*degree correction* of the STIR paper, Definition 4.12, multiplies the
quotient by $\sum_{l=0}^{\vert G_i \vert} (\psi_i X)^l$, for a challenge
$\psi_i \in \mathbb{E}$, which restores $d_i$ coefficients. The domain of
the next word, $L_i$, is half as long as $L_{i-1}$, while the number of
coefficients drops by the factor $\mathsf{k}$. So the rate drops by the
factor $\mathsf{k} / 2$ in every round. This is how STIR differs from FRI,
where the rate stays the same.

The queries of full round 1, $t_0$ of them, are the *first-round queries*.
They are made to $v_0$. The verifier of the STARK opens one row of the main,
auxiliary and quotient tables for each of them, as it does for each FRI
query.

`AUTORESEARCH.md`, section *Soundness*, defines $\lambda$ and the
*predecessor*. In this specification, the predecessor is `triton-vm`
`2eb529e6`, `tasm-lib` `8d0c3d7c` and `twenty-first` `d30ba460`, the
`master` of each, except that `tasm-lib` `8d0c3d7c` adds a document to
`master`. Its
low-degree test is FRI with $t = 80$ queries. It has $\lambda = 80$ in the
proven and $\lambda = 136.31$ in the conjectured regime.

## The Change

1. **STIR is the low-degree test.** `Stark::ldt` chooses STIR at every
   padded height, unless a caller selects FRI with
   `Stark::with_ldt_choice`. Commit `553da899` chose FRI below $2^{17}$ in
   the conjectured regime and below $2^{16}$ in the proven regime. With the
   parameters of this change, STIR's proofs are smaller than FRI's at every
   padded height from $2^8$ to $2^{20}$, in both regimes. The test
   `print_various_ldt_parameters` gives the size of the low-degree test's
   part of the proof, the only part that differs. In the conjectured regime,
   it is 23 KiB instead of 76 KiB at $2^8$, and 135 KiB instead of 524 KiB
   at $2^{20}$. The section *The Implemented Protocol* of the chapter STIR
   Soundness states the protocol in full.
2. **The folding factor is $\mathsf{k} = 8$.** It is the new field
   `Stark::log2_stir_folding_factor`, with default 3. The proof does not
   encode $\mathsf{k}$.
3. **The conjectured regime is the default.** `ProximityRegime::default()`
   becomes `Conjectured`. `Proven` stays available through
   `Stark::with_soundness`. The low-degree test derives the number of its
   first-round queries from the regime, as section
   [Parameters](#parameters) describes, for FRI and STIR alike. It is 84 in
   the conjectured and 173 in the proven regime. The predecessor's FRI makes
   80 queries in both regimes.
4. **Every round makes at least 13 queries.** Section
   [Parameters](#parameters) explains why.
5. **The recursive verifier verifies STIR.** tasm-lib's `StarkVerify` runs
   the low-degree test with the new snippet `StirVerify`, and the FRI
   snippets are removed. Section [tasm-lib](#tasm-lib) describes it.
6. **FRI is deprecated.** `LdtChoice::Fri`, `Stark::fri`,
   `VerifierPostscript::Fri` and the public types of the module `fri` are
   marked `#[deprecated]`. FRI keeps working, so that proofs made with it
   can still be verified; a later major release removes it.
7. **The number of proof items.** The new method `Stark::num_proof_items`
   gives the number of proof items of a proof of a given padded height, for
   the low-degree test in use. It replaces counting FRI's rounds with
   `Stark::fri(padded_height).num_rounds()`, which consumers such as
   neptune-core use to bound the number of proof items.

## Parameters

**The numbers of queries.** `StirParameters::try_into_stir` computes, for
$0 \leqslant i \leqslant M$,

$$ t_i = \max\left(13, \left\lceil \frac{\mathsf{sec}}{-\log_2\left(1 - \delta(\rho_i)\right)} \right\rceil\right) , $$

where $\mathsf{sec} = 160$ is the field `Stark::security_level`. In the
conjectured regime, $\delta(\rho) = 1 - \tfrac{21}{20} H_q(\rho)$. In the
proven regime, $\delta(\rho) = 1 - \tfrac{21}{20} \sqrt{\rho}$. The function
$H_q(\rho) = \rho \log_q(q - 1) - \rho \log_q \rho - (1 - \rho) \log_q (1 - \rho)$
is the $q$-ary entropy function. Over an alphabet of $q$ letters,
$q^{H_q(x) n}$ approximates the number of words within relative distance $x$
of a fixed word of length $n$. Section *Conjectured Regime* of the chapter
Soundness introduces it, as $\mathcal{H}_p$ over $\mathbb{F}$, with a
reference.

The formula chooses $t_i$ so that $(1 - \delta(\rho_i))^{t_i} \leqslant
2^{-\mathsf{sec}}$: each round's query error alone is at most
$2^{-\mathsf{sec}}$ at the radius $\delta(\rho_i)$. The number $\mathsf{sec}$ is not $\lambda$. The chapter computes
$\lambda$ from all error terms, each at the radius that minimizes the total,
and both its values are below 160.

The minimum of 13 queries corrects the formula. In the conjectured regime,
the formula counts $-\log_2 \tfrac{21}{20} H_q(\rho_i)$ bits for each query
of round $i$. The chapter STIR Soundness uses a smaller radius, because its
bound on the number of codewords near a word grows exponentially as the
radius approaches $1 - \rho_i$. So each query contributes fewer bits in the
chapter than in the formula. This holds in every round, but it matters
where it determines $\lambda$. The search in the next paragraph shows that,
at $N = 2^{28}$, these are the last two rounds, which make the fewest
queries. Without the minimum, the conjectured $\lambda$ is 126.66. With it,
it is 136.93.

The value 13 was found as follows, for the protocol with padded quotient
sets that preceded the degree correction (`triton-vm` `b2244985`), whose
conjectured $\lambda$ was 137.92 with the minimum and 127.61 without it. The test
`soundness_chapter_agrees_with_code` was modified to vary the numbers of
queries at $N = 2^{28}$, where STIR has 7 full rounds and the final round.
It tried every way of adding at most 3 queries to these 8 rounds. Only one
brings the conjectured $\lambda$ to at least 136.31: one more query in full
round 7, from 12 to 13, and two more in the final round, from 11 to 13. The
minimum of 13 adds exactly these. No way of adding 2 queries reaches 136.31;
the best reaches 133.37. Raising $\mathsf{sec}$ instead also reaches 136.31,
at $\mathsf{sec} = 190$. That adds 16 first-round queries alone, and each of
them opens a row of three tables.

The minimum is a fitted constant. A better derivation takes a security level
and a regime, and finds the parameters at which the chapter's $\lambda$
equals that security level. It is a separate change.

**The out-of-domain points.** The code derives $\mathsf{s}_i$ from
the STIR paper, Lemma 4.5, with the number of codewords near a word given by
`ReedSolomonCode::log2_list_size`. For the default parameters,
$\mathsf{s}_i = 2$ in every round. In the conjectured regime, that function
returns a number that does not depend on the radius, unlike the chapter's
bound. The chapter computes the error of the out-of-domain points with its
own bound and $\mathsf{s}_i = 2$. At $N = 2^{28}$, the largest of these
errors is $2^{-160.7}$ in both regimes, so $\mathsf{s}_i = 2$ suffices.

**The number of full rounds.** The rounds continue while folding leaves the
word with more than $\mathsf{k} + 1$ coefficients. The final round then
folds once more.

**The default instances.** In the conjectured regime, the default, at the
padded height $2^{20}$ of the workload of `AUTORESEARCH.md`, and at the two
padded heights for which the chapter reports $\lambda$:

| $N$ | $\vert D \vert$ | $M$ | $t_0, \ldots, t_M$ | $\mathsf{s}_i$ |
| ---: | ---: | ---: | :--- | ---: |
| $2^{20}$ | $2^{23}$ | 4 | 84, 42, 28, 21, 17 | 2 |
| $2^{21}$ | $2^{24}$ | 4 | 84, 42, 28, 21, 17 | 2 |
| $2^{28}$ | $2^{31}$ | 7 | 84, 42, 28, 21, 17, 14, 13, 13 | 2 |

**Soundness.** The chapter STIR Soundness computes, for the default
parameters at $N = 2^{28}$:

| | proven $\lambda$ | conjectured $\lambda$ |
| :--- | ---: | ---: |
| Predecessor, FRI with $t = 80$ | 80.00 | 136.31 |
| This change, STIR with $\mathsf{k} = 8$ | 81.54 | 136.93 |

Both values are at least the predecessor's, as rule 1 of `AUTORESEARCH.md`
requires. The values of this change rely on the assumption on curves of
section [Soundness](#soundness). With the proven bound for curves of the
STIR paper, Theorem 4.1, instead, the proven $\lambda$ is 80.79; in the
conjectured regime, the chapter uses no other bound, and $\lambda$ stays
136.93. The test `soundness_chapter_agrees_with_code` checks all six values
of this paragraph and the table.

## Implementation

### triton-vm

The rebased commit `0eea5a08` adds `Stir` beside `Fri`, behind the trait
`LowDegreeTest`, and `Stark::ldt`, which chooses between them. The commits
after it change the following.

- **Performance of the prover.** It builds the Merkle trees, and
  interpolates and evaluates, in parallel. It divides out the zerofier with
  the parallel clean division of `twenty-first`, for polynomials over the
  extension field; see section [twenty-first](#twenty-first).
- **Queries with replacement.** The in-domain queries are sampled
  independently and uniformly, with replacement. Commit `553da899` instead
  made more queries than $t_i$, so that at least $t_i$ of them stayed
  distinct after reduction to the folded domain. In the conjectured regime,
  it made 95 to 160 first-round queries instead of 84. The STIR paper does
  not need distinct queries: Construction 5.2 samples them independently,
  and Lemma 5.4 bounds the error of round $i$'s queries by
  $(1 - \delta_{i-1})^{t_{i-1}}$ without using distinctness.
- **Degree correction as in the STIR paper.** Commit `b2244985` replaced
  the degree correction by quotient sets padded to a fixed size. Commit
  `98ad4af6` reverts it. The prover now removes repeated points from the
  union of query points and out-of-domain points, as the verifier does, so
  both correct the degree with the same number of terms.
- **Data for a recursive verifier.** The postscript of `Stir::verify`
  contains the quotient set and its values in every full round, and the
  polynomial of the final round.
- **Parameters.** The folding factor is a field of `Stark`, the default
  regime is `Conjectured`, and every round makes at least 13 queries.
- **Deprecation of FRI** (commit `4df7da9b`) and **`Stark::num_proof_items`**
  (commit `c037e71a`), items 6 and 7 of section [The Change](#the-change). A
  test compares `Stark::num_proof_items` with the items of proofs, for FRI
  and for STIR with and without full rounds.
- **Specification.** The chapter STIR Soundness is new. The chapters
  Soundness and FRI Soundness are regenerated for the new default
  parameters. The chapter FRI Soundness notes that FRI is deprecated.

### tasm-lib

`StarkVerify` calls `DeriveStirFromStark`, which writes the STIR parameters
for the proof's padded height to memory. It then calls `StirVerify<K>`,
whose constant parameter $K$ is the folding factor $\mathsf{k}$. The function
`stir_verify_for` picks the snippet for $\mathsf{k} \in \{4, 8, 16, 32\}$.
The FRI snippets are removed.

The prover supplies most of what the verifier would compute, through the
secret input, and the verifier checks it.

- **Quotient polynomials.** Let $G_i$ be the quotient set of full round
  $i$, $a_p$ the value of $v_i$ at $p \in G_i$ (the value the prover
  claims at an out-of-domain point, or the folded value at a queried
  point), $Z_i = \prod_{p \in G_i} (X - p)$, and $W_i$ the points of the
  leaves that round $i + 1$ reveals. The quotient of round $i$ is the word
  $(v_i - A_i)/Z_i$ on $L_i$, with $A_i$ the polynomial of degree less
  than $\vert G_i \vert$ with $A_i(p) = a_p$. The prover supplies $A_i$;
  for every $w \in W_i$, the quotient value
  $q_w = (v_i(w) - A_i(w))/Z_i(w)$; and the polynomial
  $M_i = \sum_{p} (A_i - a_p)/(X - p) + \sum_{w} (A_i - A_i(w) + q_w (Z_i -
  Z_i(w)))/(X - w)$. After the last challenge of the transcript, the
  verifier absorbs the supplied values into the sponge and squeezes a point
  $\gamma \in \mathbb{E}$. It computes $Z_i(\gamma)$ from the points and
  checks $\sum_p (A_i(\gamma) - a_p)/(\gamma - p) + \sum_w (A_i(\gamma) + q_w
  Z_i(\gamma) - v_i(w))/(\gamma - w) = M_i(\gamma)$. As a rational function
  of $\gamma$, the left side has a pole at $p$ unless $A_i(p) = a_p$, and at
  $w$ unless $q_w$ is the quotient value. So a wrong supplied value makes the
  identity fail at all but few $\gamma$, by the Schwartz–Zippel lemma. The
  final round checks its polynomial against the folded values in the same
  way. `tasm-lib:tasm-lib/src/verifier/agreement.md` gives the exact form of
  the checks and bounds the probability that a wrong value passes.
- **Folded indices.** Several queries of a round can fold to the same index
  of $L_{i-1}^\mathsf{k}$. The prover supplies the distinct folded indices,
  in order of first occurrence. The caller writes a table to memory, the
  *proof hints*, that maps each folded index to its position in this list.
  For every query, the verifier checks that its folded index is in the list
  at the position the table gives. It also checks that the positions first
  occur in order and cover the list. So the list is exactly the distinct
  folded indices, in order of first occurrence.
- **Folding.** No check before the computation of $\gamma$ uses the folded
  values of the revealed leaves. So the verifier folds them in one pass
  after computing $\gamma$, with the running sums on the stack. It evaluates
  the supplied polynomials at $\gamma$ by Horner's rule.
- **Degree correction.** The verifier reads the quotient values $q$ of a
  leaf of round $i$ from the proof hints, and folds the values
  $q(w) (1 - (\psi_i w)^{n+1}) / (1 - \psi_i w)$ of the degree-corrected
  word, with $n = \vert G_i \vert$. The leaf's points are $w = x \omega^j$,
  for its root $x$ and the powers $\omega^j$ of a primitive
  $\mathsf{k}$-th root of unity $\omega$, which are constants of the
  program. Per leaf, it computes $\psi_i x$ and $\psi_i^{n+1} (x
  \omega^{-1})^{n+1}$; per value, it multiplies the running power by
  $\omega^{-(n+1)}$, and inverts the product of the fold's denominator and
  $1 - \psi_i w$ with one `x_invert`.

The proof hints are an argument of `StarkVerify` of their own:
`_ *claim *proof *proof_hints`. The tests cover $\mathsf{k} = 4, 8, 16, 32$
in both regimes. `tasm-lib:tasm-lib/src/verifier/agreement.md` records why
the tasm verifier accepts the proofs that the Rust verifier accepts, and
only those. It lists two exceptions, both accepted: the tasm verifier
divides by zero where the Rust verifier does not with probability below
$2^{-158}$, a completeness error; and it may accept where the Rust
verifier panics, if an out-of-domain point is a point that the next round
reads, with probability at most $Q \cdot 2^{-159}$ for a prover that
evaluates Tip5 $Q$ times, a soundness error.

Since the FRI snippets are removed, `StarkVerify` cannot verify a proof whose
low-degree test is FRI. With the default parameters, there are no such
proofs. `StirVerify` accepts every `Stark` that does not select FRI. A test
compares the number of proof items that `StarkVerify` allows with
`Stark::num_proof_items` at every padded height from $2^8$ to $2^{28}$.

### twenty-first

The prover needs `par_clean_divide` for polynomials over the extension field.
`twenty-first` `master` has it for the base field only. The branch
`audit-fixes` of `twenty-first`, not yet merged, makes it generic over the
field (commit `37631a84`). `triton-vm` and `tasm-lib` depend on that branch,
at commit `dfc5ae84`, through `[patch.crates-io]`. Before their pull
requests are merged, `audit-fixes` must be merged into `twenty-first` and
released, and the patch replaced by that release.

## Soundness

The chapter STIR Soundness bounds the knowledge error of Triton VM's IOP with
STIR. It applies the STIR paper, Lemma 5.4, after rounds 1 to 4 of the
chapter Soundness. It treats each point at which the implementation differs
from Construction 5.2. Section
[Where the Source Did Not Match Triton VM](#where-the-source-did-not-match-triton-vm)
lists them. Section [Parameters](#parameters) gives $\lambda$.

The cited proven bounds on Reed-Solomon codes cover lines: for words $f$ and
$g$, they bound the number of challenges $z$ for which $f + z g$ is close to
the code while $f$ and $g$ are not. Such a $z$ is an *exceptional challenge*.
STIR combines $\mathsf{k}$ words $f_0, \ldots, f_{\mathsf{k}-1}$ with the
powers of one challenge, as $\sum_j z^j f_j$. This is a curve of degree
$\mathsf{k} - 1$. The chapter assumes, in both regimes, that such a curve has
at most $\mathsf{k} - 1$ times as many exceptional challenges as a line. For
the first fold, it assumes a stronger form, in which the close codewords
agree with the words on a common set. The chapter states both. The STIR
paper's Theorem 4.1 proves a weaker bound for curves, which section
[Parameters](#parameters) also uses.

The change does not touch the AIR. The hypotheses (AIR1) and (AIR2) of
`AUTORESEARCH.md`, section *Proving Soundness*, and the AIR audit therefore
do not apply to it.

## Completeness

The chapter Completeness covers STIR (`triton-vm` commits `8b42ad59` and
`98ad4af6`). The verifier of STIR divides by the zerofier of a round's
quotient set at points of $L_i$. This is zero only if an out-of-domain point
of the round lies in $L_i$, since the query points lie in
$L_{i-1}^\mathsf{k}$, which is disjoint from $L_i$. The degree correction
divides by $1 - \psi_i w$ only where it is not zero. The prover divides only
as polynomials, exactly. The term
$\varepsilon_\mathsf{STIR} = \sum_i \mathsf{s}_i \vert L_i \vert /
\vert \mathbb{E} \vert < 2 \vert D \vert / \vert \mathbb{E} \vert$
replaces FRI's term for the last round. At $N = 2^{28}$, $\log_2
\varepsilon_\mathsf{C} = -155.4$, against $-155.5$ for the predecessor.

## Zero-Knowledge

The chapter Zero-Knowledge covers STIR (`triton-vm` commit `8b42ad59`). Its
argument for the batch randomizer makes the polynomial behind the batched
word uniform and independent of the trace. So every value that the
low-degree test reveals of it is independent of the trace, including the
$\mathsf{k}$ values of $v_0$ in each leaf that STIR reads, however many
there are. The rows of the tables are opened at one point per first-round
query, as with FRI. So the number of trace randomizers, $t_0$ plus 25, is
unchanged.

## Where the Source Did Not Match Triton VM

The chapter STIR Soundness treats each of the following.

- **Curves instead of lines.** See section [Soundness](#soundness).
- **Out-of-domain points from the whole field.** The STIR paper samples
  out-of-domain points outside the domain. The implementation samples them
  from all of $\mathbb{E}$. The chapter adds the probability that one lies
  in the domain.
- **No fill oracle.** Construction 5.2 gives the verifier an oracle for the
  values of the quotient at the points of the quotient set that lie in the
  domain. The implementation has none. The chapter shows that the domains
  $L_i$ satisfy the condition of the STIR paper, Remark 5.3, under which the
  oracle is not needed.
- **The first word.** The prover commits to $v_0$ separately from $y$. For
  each first-round query, the verifier of the STARK compares $v_0$ with $y$
  at one of the $\mathsf{k}$ points of the leaf
  (`CombinationCodewordMismatch`). Because the first fold involves this
  separately committed word, the chapter makes the stronger assumption of
  section [Soundness](#soundness) for it. Its section *The Assumption on
  Curves* states the assumption and the reason.

## Expected Effect on the Metrics

Compared with the predecessor. The metrics, their symbols and the workload,
two-to-one recursive verification of padded height $2^{20}$, are those of
section *Metrics* of `AUTORESEARCH.md`. The workload runs `StarkVerify`, so
the table heights depend on the tasm verifier of the low-degree test. The
numbers below come from a measurement of an instance with $t_0 = 80$, which
the change no longer produces. The measurement of section *Measurement
Procedure* of `AUTORESEARCH.md` replaces them.

- **The proof size decreases** by about 34 %, from 1,115,720 to 734,536
  bytes. After the first round, STIR makes 42, 28, 21 and 17 queries in 4
  rounds, where FRI makes 80 queries in each of its 14 folding rounds. With
  $t_0 = 84$, the first round opens 4 more rows.
- **The maximal row count** is the height of the RAM table, for STIR and
  for FRI. It was 613,770 with STIR and 618,978 with FRI. With $t_0 = 84$,
  the 4 more first-round queries add rows, and the maximal row count may
  exceed the predecessor's.
- **The prover times** are expected to be neutral, with no estimate of the
  size of the change. STIR's prover interpolates and evaluates a polynomial
  in every round, which FRI's does not. In return, it has fewer rounds and
  fewer Merkle trees.
- **The peak memory** is expected to be neutral. The largest word of STIR
  is $v_0$ on $D$, the same length as FRI's first codeword, and every later
  word is shorter.

**The degree correction.** One run of the harness measured `triton-vm`
`98ad4af6` with `tasm-lib` `50e8e573`, which correct the degree, against the
padded quotient sets of `fa288282` and `b5ac5491`, measured in the run of
the report. The table heights are deterministic. Padded height $2^{20}$:

| Quantity | Padded quotient sets | Degree correction |
| :--- | ---: | ---: |
| Max rows (RAM) | 636202 | 636186 |
| Processor | 568986 | 597990 |
| Op stack | 515271 | 547115 |
| U32 | 85706 | 86854 |
| Proof size (bytes) | 768256 | 767984 |

The padded height stays $2^{20}$, and the RAM table stays the tallest.
