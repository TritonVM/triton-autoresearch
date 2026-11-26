# Grinding Before the FRI Queries

## Source

- File: `ideas/ethstark.pdf`, the ethSTARK documentation, version 1.2, July 2023.
- Citation: E. Ben-Sasson, D. Brownstein, D. Carmon, L. Goldberg, D. Levit,
  D. Medini, A. Shtaierman, E. Yogev, [ethSTARK Documentation](https://eprint.iacr.org/2021/582),
  IACR ePrint 2021/582, version 1.2. This specification relies on the following parts of it:
  - §3.11.3 describes the mechanism;
  - §5.10.1 and the list after Corollary 3 in §7 use 20 bits of grinding;
  - §6.3, Theorem 6, gives the round-by-round soundness of a protocol with grinding;
  - §6.3, paragraph *Completeness*, gives its completeness;
  - §7, Theorem 8, gives the soundness of its non-interactive version.

The idea is sometimes attributed to
[DEEP-FRI](https://eprint.iacr.org/2019/336). That paper (`ideas/deep-fri.pdf`,
arXiv 1903.12243v1) does not mention grinding, proof of work, or nonces, so
this specification does not cite it.

## Notation

This specification uses the notation of the chapter
[Soundness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/soundness.md)
of Triton VM, which defines every symbol below.

| Symbol | Meaning |
| :--- | :--- |
| $\mathbb{F}$, $p$ | The base field, with $p = 2^{64} - 2^{32} + 1$ elements |
| $N$ | The padded height of the trace |
| $\rho$ | The rate of the code; $\rho^{-1}$ is the FRI expansion factor, 4 |
| $t$ | The number of FRI queries, `num_collinearity_checks` in the code |
| $h$ | The number of trace randomizers per column |
| $R$ | The number of FRI folding rounds |
| $\delta$ | The proximity parameter of FRI |
| $\varepsilon_\mathsf{query}$ | The round-by-round error of the query round, $(1 - \delta)^t$ |
| $\varepsilon_\mathsf{IOP}$ | The knowledge error of the interactive oracle proof |
| $\varepsilon_\mathsf{rbr}$, $Q$ | The round-by-round error, and the number of hash evaluations of a cheating prover |

The chapter computes $\varepsilon_\mathsf{IOP}$ in two regimes: the *proven*
regime uses only theorems on Reed-Solomon codes, and the *conjectured* regime
also assumes a conjecture. Section *Soundness* of `AUTORESEARCH.md` defines
the security level as $\lambda = -\log_2 \varepsilon_\mathsf{IOP}$ at
$N = 2^{28}$, one value per regime. It also defines the *predecessor* of a
change, the commit on which the change is merged.

The verifier's challenges come from a Tip5 sponge. A *sponge* has an internal
state. It *absorbs* a prover message into that state and *squeezes* field
elements out of it. The function `sample_indices(m, n)` squeezes field
elements, discards every element equal to $p - 1$, and returns the first $n$
remaining elements, each reduced modulo $m$. The argument $m$ must be a
power of 2.

## The Change

Let $z$ be an integer with $0 \leqslant z \leqslant 32$, the *number of grinding
bits*. The change adds a check to the query round of FRI. The check comes
after the prover's last FRI commitment, the last polynomial, and before the
query indices. In the non-interactive proof, the protocol is as follows.

1. The prover sends a *nonce* $w \in \mathbb{F}$, and the sponge absorbs it.
2. The verifier computes $i$ := `sample_indices(2^z, 1)`, an element of
   $\{0, \ldots, 2^z - 1\}$. It rejects the proof if $i \neq 0$.
3. The verifier samples the $t$ query indices, as at the predecessor.

At $z = 0$, `sample_indices(1, 1)` always returns 0, so the check accepts
every nonce. The soundness at $z = 0$ is that of the predecessor. The
transcript is not the same, since it has one more absorption and one more
squeeze.

**Probability that a nonce passes.** Model Tip5 as a random oracle, as the
chapter Soundness does. Then each squeezed element is uniform on
$\mathbb{F}$, and the first element other than $p - 1$ is uniform on
$\{0, \ldots, p - 2\}$. These $p - 1 = 2^{32}(2^{32} - 1)$ values fall into
the residues modulo $2^z$ in equal numbers, because $2^z$ divides $p - 1$ for
$z \leqslant 32$. So $i$ is uniform on $\{0, \ldots, 2^z - 1\}$, and a nonce
passes with probability exactly $2^{-z}$. The chapter Soundness gives the
same argument for the query indices, in section *Query Round*.

The source requires a hash value with $z$ leading zero bits instead. That
test does not suit Triton VM: an element of $\mathbb{F}$ is not a uniform
string of 64 bits, so a test of its leading bits accepts with a probability
close to $2^{-z}$, but not equal to it.

**The honest prover's search.** The prover tries the nonces
$w = 0, 1, 2, \ldots$. For each one, it absorbs $w$ into a copy of the sponge
state and runs the check. It sends the smallest $w$ that passes. The nonce is
therefore a function of the transcript up to the check, which has two
consequences:

- With the fixed randomness seed that the measurement harness uses, the
  proof depends on the code alone. Section *Metrics* of `AUTORESEARCH.md`
  requires this.
- A simulator for zero-knowledge can compute the nonce
  (section [Zero-Knowledge](#zero-knowledge)).

The search runs in parallel: each thread tests a block of consecutive
nonces, and the result is the smallest passing nonce over all blocks. The
number of nonces up to the first one that passes is geometric, with expected
value $2^z$. The parallel search tests at most one block per thread beyond
that nonce. Each test costs one absorption and one squeeze, which is two Tip5
permutations.

## Parameters

The change adds the parameter $z$ to `Stark` and changes $t$. For the default
parameters, this specification sets

$$ z = 20, \qquad t = 70 . $$

The predecessor has $t = 80$ and no grinding. The value $z = 20$ is the one
the source uses. The rest of this section explains $t$.

**What grinding changes in the analysis.** Theorem 6 of the source states
the following. If grinding with $z$ bits is added to a round, the
round-by-round error of that round is multiplied by $2^{-z}$. The check is
part of the query round, so the query error $\varepsilon_\mathsf{query}$ of
the chapter Soundness becomes $2^{-z} (1 - \delta)^t$. Grinding changes no
other error term. Lowering $t$ lowers $h$, which changes the other terms
slightly; the table below includes this.

**Why the conjectured regime decides $t$.** In the proven regime,
$\varepsilon_\mathsf{IOP}$ is the query term alone, to two decimals. Each
query contributes one bit, and $z$ bits of grinding add $z$ bits to
$\lambda$. In the conjectured regime, several other terms are within a few
bits of the query term, and grinding lowers only the query term. At
$t = 80$, 20 bits of grinding raise the proven $\lambda$ from 80.00 to
100.00. The same grinding raises the conjectured $\lambda$ only from 136.31 to
144.27. So the conjectured regime bounds how many queries grinding can
replace.

**The table.** For each $z$, the column "smallest $t$" gives the smallest $t$
at which the proven $\lambda$ is at least 80 and the conjectured $\lambda$ at
least 136.31. These are the values of the predecessor. The column "formula $t$"
gives the value that `Stark::new` computes, as defined below. All values are
at $N = 2^{28}$.

| $z$ | smallest $t$ | proven $\lambda$ | conjectured $\lambda$ | formula $t$ | proven $\lambda$ | conjectured $\lambda$ |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 80 | 80.00 | 136.31 | 80 | 80.00 | 136.31 |
| 8 | 76 | 84.00 | 136.88 | 76 | 84.00 | 136.88 |
| 12 | 74 | 86.00 | 137.17 | 74 | 86.00 | 137.17 |
| 16 | 71 | 87.00 | 136.60 | 72 | 88.00 | 137.47 |
| 20 | 69 | 89.00 | 136.90 | 70 | 90.00 | 137.77 |
| 24 | 67 | 91.00 | 137.21 | 68 | 92.00 | 138.07 |
| 28 | 64 | 92.00 | 136.61 | 66 | 94.00 | 138.38 |
| 32 | 62 | 94.00 | 136.92 | 64 | 96.00 | 138.69 |

To compute these values, `soundness_chapter_agrees_with_code` in
`triton-vm:triton-vm/src/stark/soundness_doc.rs` was modified in two ways.
The computed `eps_queries` was lowered by $z$, and the test looped over $z$ and
$t$. The modified test was run on the branch `asz/automatic-security-check`. The FRI it computes for is that of section
*FRI* of the chapter Soundness (`FriVariant::Described`). This table is not
checked by code. The change makes the same modification to the test
permanently, for its own $z$ and $t$, as item 1 of section *Verifying the
Proof of Soundness* of `AUTORESEARCH.md` requires. The chapter's results
table, which the test checks, then replaces this table as the record.

**How `Stark::new` computes $t$.** At the predecessor, `Stark::new(security_level, log2_of_fri_expansion_factor)`
computes $t = \max(1, \lfloor \texttt{security\_level} / \log_2 \rho^{-1} \rfloor)$.
After the change, it sets $z = 20$ and computes
$t = \max(1, \lfloor (\texttt{security\_level} - z) / \log_2 \rho^{-1} \rfloor)$,
with saturating subtraction. For the default security level of 160, this
gives $t = 70$. The formula counts $\log_2 \rho^{-1}$ bits for each query,
plus $z$ bits for grinding, as the field `security_level` does at the
predecessor. The chapter Soundness, in its note after the results table,
shows that the count per query is too optimistic. The change keeps the
formula anyway: for every $z$ in the table, the formula gives a $t$ at least
as large as the smallest $t$, so it keeps both $\lambda$ at least as large as at the
predecessor. The formula's $t$ exceeds the smallest $t$ by at most 2. A
better formula is a separate change.

**FRI folding rounds.** `Fri::num_rounds` stops folding
$\lfloor \log_2 t \rfloor + 1$ rounds before the code has dimension 1, so $R$
depends on $t$. For $64 \leqslant t \leqslant 127$, $R$ is the same as at
$t = 80$. For every $z$ in the table, the formula gives $t \geqslant 64$, so the
change leaves $R$ unchanged.

## Implementation

### triton-vm

- **Parameter.** Add a field `num_grinding_bits: usize` to `Stark`, documented
  with its range $0 \leqslant z \leqslant 32$. `Stark::new` sets it as the
  section [Parameters](#parameters) describes.
  `Stark` derives `Serialize` and `Deserialize`, so the new field changes the
  serialized form of `Stark`. This is a breaking change to the public
  API, and the changelog of triton-vm says so.
- **Proof item.** Add a variant `ProofOfWork(BFieldElement)` to `ProofItem` in
  `proof_item.rs`, with `include_in_fiat_shamir_heuristic` returning `true`.
  The nonce determines the check, so the sponge must absorb it.
- **Prover.** In `FriProver`, between `send_last_polynomial` and
  `sample_first_round_collinearity_check_indices`, search for the nonce as
  section [The Change](#the-change) describes, then enqueue it. The search
  clones the sponge of the proof stream for each test. The proof stream's
  own sponge does not change until the nonce is enqueued. `Fri` gets a field
  `num_grinding_bits`, which `Stark::fri` sets.
- **Verifier.** In `FriVerifier::compute_last_round_folded_partial_codeword`,
  before `sample_first_round_collinearity_check_indices`, dequeue the
  `ProofOfWork` item. Then call `sample_indices(2^z, 1)` on the proof
  stream's sponge, and return a new error
  `FriValidationError::InsufficientProofOfWork` if the result is not 0. This
  function is the one in which the verifier samples the query indices, so
  the check goes there.
- **Tests.** For $z \geqslant 1$, add a negative test that replaces the nonce
  of an honest proof with one that fails the check and expects
  `InsufficientProofOfWork`. Extend the test of
  `include_in_fiat_shamir_heuristic` to the new variant.
- **Specification.** Update the chapters Soundness, Completeness and
  Zero-Knowledge as the next sections describe. Update the chapter FRI
  Soundness in the same way as the chapter Soundness. Add the new proof item
  to the description of the proof stream.

### tasm-lib

- In `verifier/fri/verify.rs`, between dequeuing the last polynomial and
  sampling the query indices, dequeue the item with
  `DequeueNextAs::new(ProofItemVariant::ProofOfWork)`. Then call the snippet
  `SampleIndices` of `hashing/algebraic_hasher/sample_indices.rs` with upper
  bound $2^z$ and count 1, and assert that the result is 0.
- Add `num_grinding_bits` to `FriVerify` and set it in
  `fri/derive_from_stark.rs`.
- Update `verifier/agreement.md` with the new check. Item 4 of section
  *Verifying the Proof of Soundness* of `AUTORESEARCH.md` requires the Rust
  and tasm verifiers to end with the same sponge state. That test covers the
  new absorption and the new squeeze.

### twenty-first

No change. `Tip5::sample_indices` already accepts every power of 2 as the upper bound,
including $2^0$.

## Soundness

The chapter Soundness changes in four places.

1. **The Interactive Oracle Proof.** Define $z$, and add the check to the
   description of the query round in the list of rounds. In the interactive
   protocol, the prover sends $w$ with its last FRI message. The verifier's
   challenge in the query round consists of a uniform $r \in \{0, \ldots, 2^z - 1\}$
   and the query indices $\sigma$, and the verifier rejects if $r \neq 0$.
   This is the protocol with grinding of Theorem 6.
2. **Query Round.** Cite [ethSTARK, §6.3, Theorem 6](https://eprint.iacr.org/2021/582)
   for the error $2^{-z} (1 - \delta)^t$. Theorem 6 is stated for
   round-by-round soundness. The chapter also needs the knowledge variant,
   which it derives as follows. In the interactive protocol, $r$ and
   $\sigma$ are independent uniform samples. The event $r = 0$ is
   therefore independent of the event that $\sigma$ lifts the doom. This is
   the step of the proof of Theorem 6, and it does not use the falsity of the
   claim. The extractor argument of section *Knowledge Soundness* concerns
   round 1 only, so it is unaffected.
3. **From IOP to Non-Interactive Proof.** The chapter already cites
   [ethSTARK, Theorem 8](https://eprint.iacr.org/2021/582), which covers
   grinding. In the non-interactive proof, $r$ is $i$ of section
   [The Change](#the-change), computed by the squeeze right after the sponge
   absorbs $w$. The query indices $\sigma$ come from the following squeezes. In the
   random-oracle model, each new nonce $w$ gives a new, independent and
   uniform pair $(r, \sigma)$. This matches the compiled protocol with
   grinding of Theorem 8. The chapter states this mapping. Every nonce that a
   cheating prover tests is a hash evaluation, so $Q$ counts it, and the
   bound $Q \cdot \varepsilon_\mathsf{rbr}$ needs no other change.
4. **Concrete Numbers.** Add `num_grinding_bits` to the constants table, and
   regenerate the results table. In section *Verifier Checks*, add a row for
   the new check, relied on by *Query Round*.

The change does not touch the AIR, so the hypotheses (AIR1) and (AIR2) of
`AUTORESEARCH.md` and the AIR audit do not apply to it.

## Completeness

In the interactive protocol of item 1 above, the honest prover fails with
probability $1 - 2^{-z}$, since its $w$ passes only if $r = 0$ (source, §6.3,
paragraph *Completeness*). The rule on completeness in `AUTORESEARCH.md`
concerns the non-interactive proof, in which the honest prover searches over
nonces. That prover fails only if none of the $p$ elements of $\mathbb{F}$
passes. In the random-oracle model, this has probability
$(1 - 2^{-z})^p \leqslant e^{-p/2^z}$. For $z \leqslant 32$, $p / 2^z$ is
larger than $2^{32} - 1$, so the probability is at most $e^{-(2^{32} - 1)}$. The
chapter Completeness lists this source of error. `AUTORESEARCH.md` requires
the changelog entry to record $\log_2 \varepsilon_\mathsf{C}$ before and
after. The change in $\varepsilon_\mathsf{C}$ is far below the precision of
that record.

## Zero-Knowledge

The simulator of the chapter Zero-Knowledge produces the transcript in order.
When it reaches the check, it answers the oracle queries of the search as it
answers every other oracle query, and takes the smallest passing nonce, as
the honest prover does. The nonce is then a function of the transcript up to
the check and of the oracle. It has the same distribution in the simulated
transcript as in an honest one. The chapter Zero-Knowledge adds this
argument.

The change also lowers $t$, and with it $h$, since
`Stark::num_trace_randomizers` depends on $t$. The chapter Zero-Knowledge
uses both constants. Item 7 of section *Verifying the Proof of Soundness* of
`AUTORESEARCH.md` checks them against the code.

## Where the Source Did Not Match Triton VM

- **Leading zeros.** The source requires $z$ leading zero bits (§3.11.3).
  This specification uses `sample_indices(2^z, 1) = 0` instead, as section
  [The Change](#the-change) explains.
- **Nonce size.** The source uses a 64-bit nonce. This specification uses one
  element of $\mathbb{F}$. It has $p \approx 2^{64}$ values and adds one
  element to the proof.
- **Grinding in other rounds.** Theorem 6 allows grinding in every round. The
  source's parameters for 128 bits use 4 bits of grinding in the folding
  rounds. This specification grinds only in the query round. In the
  conjectured regime, the terms of the folding rounds are close to the query
  term, so grinding there could also lower $t$. That is a separate idea.
- **Order of FRI's last messages.** In Triton VM, the verifier samples the
  evaluation point of the last polynomial after the query indices. This
  specification leaves that point where it is. After the check, the prover
  sends only openings and authentication paths. The Merkle roots that the
  sponge absorbed before the check bind these. The check therefore follows
  every commitment of the prover, as §3.11.3 requires.

## Expected Effect on the Metrics

With $z = 20$ and $t = 70$, compared with the predecessor. The metrics are those of
section *Metrics* of `AUTORESEARCH.md`.

- **The maximal row count $H$ decreases.** The work of `StarkVerify` for the
  queries is proportional to $t$. For each query, it authenticates one path
  in the trees of the main, auxiliary and quotient tables and in each of the
  $R$ FRI trees. This work decreases by $10/80 = 12.5\,\%$. The check adds
  one dequeue, one call of `SampleIndices` and one assertion, a number of
  rows that does not depend on $N$. Which share of $H$ the queries make up is
  not known before measurement.
- **The proof size $S$ decreases**, for the same reason. The opened rows and
  authentication paths shrink by up to 12.5 %, and the nonce adds one field
  element.
- **The prover times $T_\mathsf{C}$ and $T_\mathsf{F}$** change in two
  directions. The search costs about $2 \cdot 2^{20}$ Tip5 permutations,
  divided among the prover's threads. Fewer queries, and $h = 95$ instead
  of 105, save a little work in opening rows and in the low-degree
  extension. The noise margin for time is 3 %. The harness does not yet
  exist, so the prover time of the workload is not known, and a sequential
  search could exceed that margin. The search must therefore run in parallel. If
  either time metric degrades nonetheless, the implementation lowers $z$,
  and `Stark::new` computes the new $t$.
- **The peak memory $M_\mathsf{C}$ and $M_\mathsf{F}$** is expected to be
  neutral. The search holds one sponge state per thread.
- **Soundness.** At $N = 2^{28}$, the table gives the following. The proven
  $\lambda$ goes from 80 to 90, and the conjectured $\lambda$ from 136.31 to 137.77.
