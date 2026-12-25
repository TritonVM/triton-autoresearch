# PLONK for the Evaluation of the AIR

*Exploratory draft of 2026-12-25, for idea I19.* Nothing here is implemented
except two measuring tools (section [Measurements](#measurements)). Section
[Open Items](#open-items) lists what is not settled, and section
[Questions for the Driver](#questions-for-the-driver) what needs a decision.

## Source

- Row I19 of the table *Ideas* of `AUTORESEARCH.md`: one PLONK IOP for both
  evaluations of the AIR in the two-to-one verifier $V_2$, with tuple
  obligations of idea I5.
- [specs/univariate-relativity.md](univariate-relativity.md), idea I5: the
  instruction `write_pcs` and evaluation obligations, on which this design
  rests. Its section *Applications* names this use: a proof with fresh
  commitments for the evaluation of the AIR.
- PLONK: [Gabizon–Williamson–Ciobotaru, ePrint 2019/953](https://eprint.iacr.org/2019/953).
  The locators of the permutation argument and of the protocol are still to
  be checked against the linked version (section [Open Items](#open-items)).

## Notation

Notation as in [specs/univariate-relativity.md](univariate-relativity.md):
$\mathbb{F}$ and $\mathbb{E}$ are the base field and its extension of degree
3, $D$ is the domain of the committed words of a proof, $d_y$ is the degree
bound of its batched DEEP word, and $V_2$ is the two-to-one verifier.

| Symbol | Meaning |
| :--- | :--- |
| $k$ | The number of evaluations of the AIR that one PLONK proof covers; $k = 2$ in $V_2$ |
| $\mathcal{C}$ | The circuit of one evaluation of the AIR (section [The Circuit](#the-circuit)) |
| $n_1$, $n$ | The number of rows of $\mathcal{C}$, and $n := k n_1$, both powers of 2 |
| $H$ | The subgroup of $\mathbb{F}^\times$ of order $n$, with generator $\omega$ |
| $a, b, c$ | The wire polynomials |
| $z$, $s$ | The permutation accumulator and the input accumulator |
| $t$ | The quotient polynomial |
| $\mathsf{P}$ | The tuple of the nine fixed polynomials $q_M, q_L, q_R, q_O, q_C, q_\mathsf{in}, \sigma_a, \sigma_b, \sigma_c$ |
| $\beta, \gamma, r, \lambda, \zeta$ | The challenges of the PLONK IOP, all in $\mathbb{E}$ |
| $\pi_j$ | A proof of the recursion chain; $\pi_{j+1}$ is the proof that $V_2$ accepts $\pi_j$ and $\pi'_j$ |

$\mathsf{P}$ is set in sans-serif to keep it apart from the polynomials $P_l$
of an obligation.

## The Relation

Let $\pi$ be a proof of Triton VM. After round 3 of the chapter Soundness,
the verifier knows the following elements of $\mathbb{E}$:

- the out-of-domain rows: the main and the auxiliary row at the
  out-of-domain point $z$ and at $z\omega_\mathsf{trace}$, 385 + 96 + 385 +
  96 = 962 elements;
- the challenges of round 2;
- the quotient weight $\alpha$;
- the inverses of the four zerofiers (initial, consistency, transition,
  terminal) at $z$;
- the out-of-domain value $Q$ of the quotient, which the verifier computes
  from the out-of-domain quotient segments.

Call this list the *input* $\mathbf{x}(\pi)$ of $\pi$. The *AIR relation*
holds for $\mathbf{x}$ if

$$ \sum_{c < 625} \alpha^{624 - c} \, C_c(\text{rows}, \text{challenges}) \, Z^{-1}_{\mathsf{type}(c)} = Q , $$

where $C_0, \ldots, C_{624}$ are the constraints of the AIR after degree
lowering, in the order of the recursive verifier, and
$Z^{-1}_{\mathsf{type}(c)}$ is the inverse zerofier of the type of $C_c$.
This is the check that the recursive verifier performs today, in
`air_constraint_evaluation`, `divide_out_zerofiers` and
`horner_of_625_xfes`. The PLONK IOP of this specification proves that the
AIR relation holds for $\mathbf{x}(\pi_j)$ and $\mathbf{x}(\pi'_j)$, and
$V_2$ performs it instead of the two evaluations.

## The Circuit

The circuit $\mathcal{C}$ evaluates the left side of the AIR relation minus
$Q$ and requires the result to be zero. It is compiled from the same
multicircuit from which `triton-vm/build.rs` generates the Rust and the tasm
evaluation of the constraints: `Constraints::all()` after
`lower_to_target_degree_through_substitutions`.

**Gates.** Each row of $\mathcal{C}$ is one gate of PLONK,

$$ q_M a b + q_L a + q_R b + q_O c + q_C = 0 , $$

with selectors in $\mathbb{F}$. Every node of the multicircuit with two
non-constant operands becomes one gate. A node that multiplies by a constant
or adds a constant is folded into the selectors of the gate that consumes
it, unless more than one gate consumes it. The multicircuit has no constant
in $\mathbb{E} \setminus \mathbb{F}$, so all selectors lie in $\mathbb{F}$.

**Inputs.** The first rows of $\mathcal{C}$ hold the input, three elements
per row in $a$, $b$ and $c$, with $q_\mathsf{in} = 1$ and all gate selectors
0. The input is laid out in the order in which it lies in the memory of the
recursive verifier, so that the verifier can process it with `x_horner3`.

**Size.** Counted by the example `air_circuit_size` (section
[Measurements](#measurements)):

| Part | Count |
| :--- | ---: |
| Constraints after degree lowering | 625 |
| Multiplications of two non-constant nodes | 2,830 |
| Additions of two non-constant nodes | 3,829 |
| Operations with a constant, consumed by one gate (folded) | 1,496 |
| Operations with a constant, consumed by more than one gate | 155 |
| Distinct out-of-domain values used: current main, current aux, next main, next aux | 385, 95, 125, 50 |
| Distinct challenges used | 65 |

With two gates per constraint for the sum with the powers of $\alpha$, and
one input row per three inputs, $\mathcal{C}$ has about
$2830 + 3829 + 155 + 2 \cdot 625 + \lceil 1033/3 \rceil \approx 8{,}400$ rows,
so $n_1 = 2^{14}$ and, for $k = 2$, $n = 2^{15}$. The number of rows hardly
matters for cost, since every committed word lives on $D$ (section
[Expected Effect on the Metrics](#expected-effect-on-the-metrics)).

## Several Evaluations of the AIR

The $k$ copies of $\mathcal{C}$ are stacked: copy $i$ occupies rows
$i n_1, \ldots, (i+1) n_1 - 1$ of $H$. The wiring connects rows within one
copy only. The fixed tuple $\mathsf{P}$ is that of the stacked circuit, so it
depends on $k$, and the number of committed polynomials does not.

The alternative that row I19 names, the wires of the copies side by side as
$3k$ columns of one tuple, keeps $\mathsf{P}$ independent of $k$ but has
$3k + 3$ committed polynomials and a row of $9k$ words in the tree of the
wires. Stacking keeps six polynomials for any $k$, which also covers more
evaluations of the AIR later, for instance $m$ out-of-domain samples per proof
under BEEP (idea I3), as $k = 2m$.

## The IOP

All challenges are squeezed from a sponge that $V_2$ initializes after it
has run both inner verifications up to their quotient check. The sponge
first absorbs, for each inner proof, the three DEEP weights that the inner
verifier squeezed right after absorbing the out-of-domain quotient segments.
Those weights depend on the inner transcript up to that point, and the input
$\mathbf{x}(\pi)$ is a function of that transcript and the claim. This binds
the PLONK challenges to the statement at the cost of two absorptions, instead
of absorbing about $2 \cdot 1033$ elements of $\mathbb{E}$.

1. **Wires.** The prover commits to $(a, b, c)$ under one root. $V_2$ reads
   the root from `NonDeterminism`, absorbs it, and squeezes $\beta$,
   $\gamma$ and $r$.
2. **Accumulators.** The prover commits to $(z, s)$ under one root. $V_2$
   absorbs it and squeezes $\lambda$.
   - $z$ is the permutation accumulator of PLONK over the three wires, with
     $z(\omega^0) = 1$.
   - $s$ is the *input accumulator*: $s(\omega^0) = 0$, and for every row
     $x \neq \omega^{n-1}$,
     $s(\omega x) = s(x) + q_\mathsf{in}(x)\bigl((r^3 - 1) s(x) + r^2 a(x) + r b(x) + c(x)\bigr)$.
     So $s(\omega^{n-1})$ is Horner's rule at $r$ over the input rows of all
     copies, and the boundary constraint $L_{n-1}(X)\,(s(X) - v) = 0$
     ties it to the value $v$ that $V_2$ computes from the inputs it knows.
3. **Quotient.** The prover commits to $t$, the sum of the six constraint
   polynomials (gate, two of $z$, three of $s$) with the powers of
   $\lambda$, divided by $X^n - 1$. $V_2$ absorbs the root and squeezes
   $\zeta \in \mathbb{E} \setminus \mathbb{F}$.
4. **Values.** The prover sends $a, b, c, t$ and $\mathsf{P}$ at $\zeta$, and
   $z$ and $s$ at $\zeta$ and $\zeta\omega$. $V_2$ computes $v$ with
   `x_horner3` over the inputs of all copies, and $L_0(\zeta)$,
   $L_{n-1}(\zeta)$ and $\zeta^n - 1$, and checks the quotient identity at
   $\zeta$.
5. **Obligations.** $V_2$ writes four evaluation obligations with
   `write_pcs`: $(a, b, c)$ at $\zeta$, $(z, s)$ at $\zeta$ and $\zeta\omega$,
   $t$ at $\zeta$, and $\mathsf{P}$ at $\zeta$, with the values of step 4. The
   proof $\pi_{j+1}$ of $V_2$ decides them, and the verifier of $\pi_{j+1}$
   checks them as part of its low-degree test. The obligations therefore do
   not propagate: each proof carries the four obligations of its own PLONK
   proof, and those of the inner proofs are decided already.

**Commitments.** The prover commits to six polynomials, $a, b, c, z, s, t$,
under three roots, one per round. The nine polynomials of $\mathsf{P}$ are
fixed, under a fourth root that is a constant of $V_2$. No round can be
merged with another: $\beta$, $\gamma$ and $r$ must follow the wires, and
$\lambda$ must follow the accumulators. PLONK's opening proofs are replaced by
the obligations, and its split of $t$ into pieces of degree $n$ is not needed,
since an obligation may have any degree bound up to $d_y$ plus its number of
points.

**Degree bounds.** Every obligation declares the degree bound $d_y + m$, for
$m$ its number of points. Its quotient then has degree bound exactly $d_y$,
and its degree correction is the identity. PLONK needs only that the
identity of step 4 is a polynomial identity of bounded degree; a bound of
about $4 d_y$ instead of about $4n$ changes the error of step 4 from about
$2^{17}/|\mathbb{E}|$ to about $2^{21}/|\mathbb{E}|$.

**Domains.** The obligations are direct if their domain has the length of
the domain $D$ of $\pi_{j+1}$. The prover of $\pi_{j+1}$ commits to the PLONK
polynomials before $V_2$ runs, so it must know that length in advance. In the
recursion chain, the padded height is the same at every step from $j$ on.
Otherwise the obligations get obligation rounds, which costs more but stays
correct. The root of $\mathsf{P}$ depends on the domain, so $V_2$ embeds the
root for one domain length, a parameter of its generator, and the workload
uses $|D| = 2^{22}$.

## Changes of the AIR

The circuit is compiled from `Constraints::all()`, so a change of the AIR
changes the circuit with no manual step. Concretely:

- A third backend of `triton-constraint-builder`, next to `RustBackend` and
  `TasmBackend`, emits the gates, the wiring and the input layout of
  $\mathcal{C}$. `triton-vm/build.rs` writes them next to
  `evaluate_constraints.rs` and `tasm_constraints.rs`.
- The Rust side computes $\mathsf{P}$ for given $k$ and $|D|$, and its root,
  once per process. The tasm generator of $V_2$ reads the root from there
  when it builds the program, as it reads other constants of triton-vm. It
  costs a low-degree extension of nine columns onto $D$ and one Merkle tree,
  a few seconds for $|D| = 2^{22}$.
- The verifier code in tasm does not depend on the circuit except through
  $n$, the number of inputs, the root of $\mathsf{P}$, and the layout of the
  input in memory. All four are generated.

A change of the AIR also changes the input $\mathbf{x}(\pi)$ when it adds or
removes columns or challenges, and that changes $n$ and the number of
`x_horner3` steps; both come from the same constants.

## Measurements

Two tools, on the branches `plonk-air-evaluation` of triton-vm and tasm-lib:

- triton-vm, example `air_circuit_size` of `triton-constraint-builder`:
  counts the nodes of the multicircuit after degree lowering, by kind. The
  table of section [The Circuit](#the-circuit) comes from it.
- tasm-lib, test `profile_plonk_shaped_direct_obligations` (ignored by
  default): proves a program that writes four direct obligations of the
  shapes of step 5, widths 3, 2, 1 and 9 with 1, 2, 1 and 1 points, and the
  same program writing to standard output, and profiles the tasm verifier on
  both. At $\log_2 |D| = 15$ the four obligations cost

| Part of `StarkVerify` | Processor | OpStack | Ram | Hash |
| :--- | ---: | ---: | ---: | ---: |
| Main loop over the first-round queries (`term_all`) | 141,624 | 130,872 | 30,996 | 0 |
| Opening the rows (`obligation_rounds_openings`) | 78,643 | 61,318 | 10,047 | 35,616 |
| Plan, setup and direct batch (`obligation_rounds`) | 9,283 | 9,466 | 2,589 | 12 |
| **Total** | **229,550** | **201,656** | **43,632** | **35,628** |

The memory holding the proof and its hints grows from 79,588 to 96,655
words.

The evaluation of the AIR that the obligations would replace costs, in
profile 14 of the report of idea I5, 48,578 Processor, 75,097 OpStack and
30,777 Ram rows per verification. **With the current verifier of direct
obligations, the design is a large loss.** Most of the cost is not
inherent:

- The degree correction computes a power of the query point per query and
  obligation with `xfe_mod_pow_u32` (`geometric`, 36,120 Processor rows here).
  With the degree bounds of section [The IOP](#the-iop), the correction is the
  identity and the power is not needed.
- The rows are hashed with the generic `hash_varlen` (44,688 Processor rows),
  where the main table uses absorptions of static size.
- The columns are combined with the powers of $\tau$ in a loop
  (`combine`, 31,920 Processor rows), where `x_horner3` combines three
  columns per instruction.
- All four obligations share the point $\zeta$, so one inverse of
  $x - \zeta$ per query point $x$ serves all of them.

What is left is the Merkle paths, one per obligation and query, and a few
instructions per obligation and query. With $84$ queries, 4 obligations and
depth 22, the paths alone are $84 \cdot 4 \cdot 22 = 7{,}392$ executions of
`merkle_step` per verification.

## Expected Effect on the Metrics

*Estimates, not measured. They assume the verifier of direct obligations is
first made cheap as described above, at about 50 Processor and 40 OpStack
rows per obligation and query, plus the Merkle paths at 2 Processor rows
per level, as in the measurement.* Per run of $V_2$, which verifies two
proofs:

| Table | Removed: two evaluations of the AIR | Added: PLONK verifier | Added: two times four obligations | Net |
| :--- | ---: | ---: | ---: | ---: |
| Processor | −97,000 | +1,500 | +63,000 | ≈ −32,000 |
| OpStack | −150,000 | +1,000 | +27,000 | ≈ −122,000 |
| Hash | 0 | +100 | +95,000 | ≈ +95,000 |

The Hash row counts 6 rows per `merkle_step` and one absorption per leaf.
From row 14 of the report of idea I5, the heights would become about
Processor and JumpStack 476k, OpStack 400k, Ram 350k and Hash 380k. The
maximal row count $H$ falls from 521,703 to about 476,000, by about 9 %,
and the padded height stays $2^{19}$. The Program table also shrinks, by the
code of the evaluation of the AIR, but it is not the bottleneck.

**Prover.** The prover of $\pi_{j+1}$ commits to four more tuples on $D$:
27 more base-field columns of low-degree extension, against 385 main, 288
auxiliary and about 15 quotient columns today, and four more Merkle trees of
$2^{22}$ leaves. Each such tree holds $2^{23}$ digests of 40 bytes, 335 MB.
On the frugal path, whose peak memory is 7.10 GB in row 14, four trees add up
to 1.34 GB if they are held at the peak. The hashing of the four trees adds
about 8 to 10 permutations per row of $D$ to about 73 today. Prover time
would likely degrade by more than the noise margin of 3 %, and memory by more
than 1 %.

**Consequence.** Alone, the change improves $H$ but probably degrades
$T_\mathsf{C}$, $T_\mathsf{F}$, $M_\mathsf{C}$ and $M_\mathsf{F}$, so it
does not improve performance by rule 2 and does not meet the merge gate of
allowance A6. It pays when the drop of $H$ helps halve the padded height,
the goal of $2^{18}$, where the prover's time and memory halve as well.
Processor at about 476k is the remaining obstacle there, with the STIR
verifier as its largest part.

**Proof size.** Four more Merkle trees opened at every first-round query.
At $\log_2 |D| = 15$ the four obligations added 17,067 words, about 136 KB;
at depth 22 more. The bound of rule 2 is 50 %.

## Soundness

*Sketch.* Let the obligations of $\pi_{j+1}$ hold, as decided by its
low-degree test. Each obligation then gives polynomials within the radius
that take the prescribed values; in the proven regime there may be several
such lists of polynomials. $\zeta$ is sampled after all three roots, so a
union bound over the lists of the three committed tuples, of sizes at most
$\ell$ each, covers the choice; $\mathsf{P}$ is fixed and honest, so its
polynomials are unique. For each choice, the terms are those of PLONK over
$\mathbb{E}$:

- **Input binding.** If the wires on the input rows differ from the input,
  Horner's rule at $r$ is a polynomial in $r$ of degree less than
  $2 \cdot 1035$, so the error is about $2^{11}/|\mathbb{E}|$.
  $r$ is sampled after the wires.
- **Permutation.** As in PLONK, about $3n/|\mathbb{E}|$ for $\beta$ and
  $\gamma$.
- **Batching with $\lambda$.** Six constraint polynomials, $5/|\mathbb{E}|$.
- **The identity at $\zeta$.** Degree about $4 d_y$, so about
  $2^{21}/|\mathbb{E}|$ at the workload.

With $|\mathbb{E}| \approx 2^{192}$, all terms together with a factor
$\ell^3$ stay below $2^{-150}$ for any list size the chapter Soundness
admits. The relation that $\pi_{j+1}$ attests grows: $V_2$ accepts the inner
proofs only if the AIR relation holds for both inputs, up to these errors and
those of the obligations.

## Completeness

The honest prover fails only if a factor $w + \beta\sigma + \gamma$ of the
permutation accumulator vanishes, at most $3n \cdot 2/|\mathbb{E}|$ over
$\beta$ and $\gamma$, or if $\zeta$ or $\zeta\omega$ lies in $H$ or $D$,
which sampling outside $\mathbb{F}$ excludes. The chapter Completeness gains
the first term, or $V_2$ squeezes $\beta, \gamma$ again until no factor
vanishes, as it does for other challenges.

## Zero-Knowledge

The outer proof reveals each committed tuple at every first-round query of
$\pi_{j+1}$ and at the points of its obligation. The wires hold values
computed from the inner proofs, which are secret input of $V_2$. So $a, b, c,
z, s$ get random multiples of $X^n - 1$ of degree at least the number of
revealed evaluations, as PLONK and the trace randomizers of Triton VM do.
$t$ cannot be blinded that way; PLONK splits it into pieces with random
offsets that cancel, and the pieces would share the root of $t$. The chapter
Zero-Knowledge needs a section for this.

## Alternatives Considered

- **Inputs through PLONK's polynomial of public inputs.** No accumulator
  $s$, but $V_2$ evaluates $\sum_i x_i L_i(\zeta)$ over about $2 \cdot 1033$
  inputs, an inversion and a few multiplications per input, instead of about
  690 executions of `x_horner3`.
- **Wires side by side** (section
  [Several Evaluations of the AIR](#several-evaluations-of-the-air)).
- **Custom gates**, such as a Horner gate that reads the next row: fewer
  rows of $\mathcal{C}$, but rows cost almost nothing here, and a rotation of
  the wires adds the point $\zeta\omega$ to their obligation.

## Open Items

1. Locators in the PLONK paper for the permutation argument, the protocol,
   and the blinding of $t$, checked against the linked version.
2. A cheaper verifier of direct obligations in tasm-lib, without which the
   design loses (section [Measurements](#measurements)). This is a change of
   its own and benefits every use of obligations.
3. The prover's memory for the four trees: whether they are held at the
   peak, and whether the frugal path can drop and rebuild them.
4. The zero-knowledge argument for $t$ and the degrees of the blinding.
5. Obligations on columns in $\mathbb{F}$: $\mathsf{P}$ has nine base-field
   columns, which the obligation format stores as nine elements of
   $\mathbb{E}$, 27 words per row instead of 9.

## Questions for the Driver

1. You expected six polynomial commitments. This design commits to six
   polynomials, $a, b, c, z, s, t$, under three roots, plus the fixed root of
   $\mathsf{P}$. Is that the count you meant, or did you count roots?
2. Stacking the copies (six polynomials for any $k$, $\mathsf{P}$ per $k$)
   or wires side by side ($3k + 3$ polynomials, one $\mathsf{P}$)?
3. Should the cheaper verifier of direct obligations (open item 2) come first,
   as its own change? I19's gains depend on it.
4. The estimates say I19 alone improves $H$ but degrades prover time and
   memory. Should it go on toward measurement anyway, as one step toward
   padded height $2^{18}$?
