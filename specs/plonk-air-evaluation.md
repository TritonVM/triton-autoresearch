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
| $n$ | The number of rows of $\mathcal{C}$, a power of 2, the same for every $k$ |
| $H$ | The subgroup of $\mathbb{F}^\times$ of order $n$, with generator $\omega$ |
| $a_j, b_j, c_j$ | The wire polynomials of copy $j < k$ of $\mathcal{C}$ |
| $W$ | The wire tuple $(a_0, b_0, c_0, \ldots, a_{k-1}, b_{k-1}, c_{k-1})$ |
| $\mu_a, \mu_b, \mu_c, \delta$ | Elements of $\mathbb{F}^\times$ such that the $3k$ elements $\mu_w \delta^j$ lie in distinct cosets of $H$ |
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
so $n = 2^{14}$. The number of rows hardly
matters for cost, since every committed word lives on $D$ (section
[Expected Effect on the Metrics](#expected-effect-on-the-metrics)).

## Several Evaluations of the AIR

The $k$ copies of $\mathcal{C}$ lie side by side: copy $j$ has its own wires
$a_j, b_j, c_j$ on the same $n$ rows, and all copies share $\mathsf{P}$, the
fixed tuple of one copy. So $\mathsf{P}$ and $n$ do not depend on $k$, and
the committed polynomials are the $3k$ wires and $z, s, t$: $3k + 3$, six for
$k = 1$.

**Gates.** The gate equation holds for every copy:
$G_j := q_M a_j b_j + q_L a_j + q_R b_j + q_O c_j + q_C = 0$ on $H$, for
$j < k$.

**Wiring.** One permutation acts on the $3kn$ wire positions and maps every
position of copy $j$ to a position of copy $j$. The identity permutation
labels position $(w, j, \omega^i)$ with $\mu_w \delta^j \omega^i$. Copy $j$
is copy 0 with every label multiplied by $\delta^j$, so its permutation
polynomials are $\delta^j \sigma_a, \delta^j \sigma_b, \delta^j \sigma_c$,
where $\sigma_a, \sigma_b, \sigma_c$ in $\mathsf{P}$ are those of copy 0.
$V_2$ gets them at $\zeta$ from $\sigma_w(\zeta)$ with one multiplication
each.

**More evaluations.** Raising $k$ widens $W$ by three columns per copy and
raises the degree of the constraint of $z$ to about $(3k + 1) n$. The
circuit, $\mathsf{P}$ and its root stay as they are.

## The IOP

All challenges are squeezed from a sponge that $V_2$ initializes after it
has run both inner verifications up to their quotient check. The sponge
first absorbs, for each inner proof, the three DEEP weights that the inner
verifier squeezed right after absorbing the out-of-domain quotient segments.
Those weights depend on the inner transcript up to that point, and the input
$\mathbf{x}(\pi)$ is a function of that transcript and the claim. This binds
the PLONK challenges to the statement at the cost of two absorptions, instead
of absorbing about $2 \cdot 1033$ elements of $\mathbb{E}$.

1. **Wires.** The prover commits to $W$ under one root. $V_2$ reads
   the root from `NonDeterminism`, absorbs it, and squeezes $\beta$,
   $\gamma$ and $r$.
2. **Accumulators.** The prover commits to $(z, s)$ under one root. $V_2$
   absorbs it and squeezes $\lambda$.
   - $z$ is the permutation accumulator of PLONK over the $3k$ wires, with
     $z(\omega^0) = 1$ and
     $z(\omega x) \prod_{j, w} (w_j(x) + \beta \delta^j \sigma_w(x) + \gamma) = z(x) \prod_{j, w} (w_j(x) + \beta \mu_w \delta^j x + \gamma)$
     for $j < k$ and $w \in \{a, b, c\}$.
   - $s$ is the *input accumulator*: $s(\omega^0) = 0$, and for every row
     $x \neq \omega^{n-1}$,
     $s(\omega x) = s(x) + q_\mathsf{in}(x)\bigl((r^{3k} - 1) s(x) + \sum_{j<k} r^{3(k-1-j)} (r^2 a_j(x) + r b_j(x) + c_j(x))\bigr)$.
     So $s(\omega^{n-1})$ is Horner's rule at $r$ over the inputs in the
     order row by row, copy by copy within a row, and the boundary constraint $L_{n-1}(X)\,(s(X) - v) = 0$
     ties it to the value $v$ that $V_2$ computes from the inputs it knows.
3. **Quotient.** The prover commits to $t$, the sum of the $k + 5$
   constraint polynomials ($G_0, \ldots, G_{k-1}$, two of $z$, three of $s$) with the powers of
   $\lambda$, divided by $X^n - 1$. $V_2$ absorbs the root and squeezes
   $\zeta \in \mathbb{E} \setminus \mathbb{F}$.
4. **Values.** The prover sends $W$, $t$ and $\mathsf{P}$ at $\zeta$, and
   $z$ and $s$ at $\zeta$ and $\zeta\omega$. $V_2$ computes $v$ with
   `x_horner3`, one step per input row and copy, alternating between the
   inputs of the copies in memory, and $L_0(\zeta)$,
   $L_{n-1}(\zeta)$ and $\zeta^n - 1$, and checks the quotient identity at
   $\zeta$.
5. **Obligations.** $V_2$ writes four evaluation obligations with
   `write_pcs`: $W$ at $\zeta$, $(z, s)$ at $\zeta$ and $\zeta\omega$,
   $t$ at $\zeta$, and $\mathsf{P}$ at $\zeta$, with the values of step 4. The
   proof $\pi_{j+1}$ of $V_2$ decides them, and the verifier of $\pi_{j+1}$
   checks them as part of its low-degree test. The obligations therefore do
   not propagate: each proof carries the four obligations of its own PLONK
   proof, and those of the inner proofs are decided already.

**Commitments.** The prover commits to $3k + 3$ polynomials, $W$, $z, s, t$,
nine for $k = 2$, under three roots, one per round. The nine polynomials of $\mathsf{P}$ are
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
  same program writing to standard output instead. With the environment
  variable `COPIES` set to $k$, the first width is $3k$, for $k$ copies side
  by side. It prints the VM profile
  of the tasm verifier on both. The obligations declare the degree bound
  $d_y$, or $d_y + m$ with the environment variable `DEGREE_PLUS_M` set. The
  proof has $\log_2 |D| = 15$ and 84 first-round queries.

The outputs are in `profiles/` of this repository, which Git ignores:
`obligations-{old,new}-{dy,dy+m}.txt` with $k = 1$, and
`obligations-new-dy+m-k2.txt` with $k = 2$, where *old* is tasm-lib
`e2a5acd6` and *new* is the cheaper verifier of section
[A Cheaper Verifier of Obligations](#a-cheaper-verifier-of-obligations).
`profiles/obligation_cost.py <file>` subtracts the profile without
obligations from the profile with them, per subroutine. Its rows, per
verification:

| Code, degree bound | `obligation_rounds` | `obligation_rounds_openings` | `obligation_rounds_term_all` | Total Processor | Total OpStack | Total Hash |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| old, $d_y$ | 9,283 | 78,643 | 141,540 | 229,550 | 201,656 | 35,628 |
| old, $d_y + m$ | 9,283 | 78,643 | 131,628 | 220,022 | 194,084 | 35,822 |
| new, $d_y$ | 10,782 | 32,637 | 93,996 | 137,499 | 113,190 | 35,628 |
| new, $d_y + m$ | 10,782 | 32,637 | 45,108 | 88,995 | 71,346 | 35,822 |
| new, $d_y + m$, $k = 2$ | 10,929 | 33,394 | 46,620 | 90,247 | 71,502 | 36,023 |

The first three columns are Processor rows.

For comparison, the evaluation of the AIR,
`tasmlib_verifier_master_table_air_constraint_evaluation` in profile 14 of
the report of idea I5 (`profiles/14-vm.md` of that worktree), costs 48,578
Processor and 75,097 OpStack rows per verification.

## A Cheaper Verifier of Obligations

The change to `tasm-lib:tasm-lib/src/verifier/obligations.rs`, on the branch
`plonk-air-evaluation`, keeps the protocol and the transcript and changes how
the tasm verifier computes two things.

- **The term of a column in the main loop.** For a column with weight
  $\kappa$, combination challenge $\tau$, points $x_i$ with barycentric
  weights $w_i$ and combined values $V_i$, the snippet computes once, after the
  last challenge, $c_{i,l} := \kappa w_i \tau^l$ for $l$ below the width and
  $n_i := -\kappa w_i V_i$. Per query, the term of the column is
  $G \cdot \sum_i (\sum_l c_{i,l} u_l + n_i)/(x - x_i)$, the same sum
  expanded, with one `xx_dot_step` per entry $u_l$ of the opened row. The
  factor $G$ of the degree correction is skipped when its exponent is 1, which
  the degree bound $d_y + m$ gives. The old code combined the row with
  $\tau$ in a loop, multiplied per point, and called `xfe_mod_pow_u32` per
  query and column, with every variable in static memory.
- **The authentication of the opened rows.** The old code hashed each row
  with the generic `hash_varlen`. The new code has one loop per remainder $r$
  of the row length modulo the rate of Tip5: it absorbs the full chunks from
  memory and the last $r$ words with the padding from a buffer, as
  `VerifyTableRows` does for the rows of the main table.

The obligation rounds keep their code. The test
`direct_obligations_of_every_row_length_modulo_the_rate` checks widths 1 to
10, which give every remainder, in both verifiers, and that a changed opened
value fails at the root check (error 713) when the nondeterminism is honest.
The agreement proof, `tasm-lib:tasm-lib/src/verifier/agreement.md`, says why
the expanded sum and the new hashing agree with the Rust verifier.

**Where the remaining rows go**, for "new, $d_y + m$" with $k = 1$, from
`profiles/obligations-new-dy+m.txt`:

| Part | Processor |
| :--- | ---: |
| `term_col_loop`, the term of 4 columns at 84 queries | 33,600 (of which `term_points` 20,496, of which `dot_loop` 5,712) |
| `term_all` outside `term_col_loop` | 11,508 |
| `open_loop`: hashing and authenticating 4 × 84 rows | 32,459 (of which `traverse`, the `merkle_step` loop, 10,080) |
| `obligation_rounds`: setup, plan, direct batch, weights | 10,782 |

`traverse` is $4 \cdot 84 \cdot 15 \cdot 2 = 10{,}080$ rows: two
instructions per level of a tree of depth 15.

## Expected Effect on the Metrics

At the workload, the trees have depth 22 instead of 15. `traverse` then has
$4 \cdot 84 \cdot 22 \cdot 2 = 14{,}784$ rows instead of 10,080, and the
Hash table $4 \cdot 84 \cdot 22 \cdot 6 = 44{,}352$ rows of `merkle_step`
instead of $30{,}240$. With everything else as measured for $k = 2$, one
verification of a proof with the four obligations costs
$90{,}247 + 4{,}704 = 94{,}951$ Processor rows. Each run of $V_2$ verifies
two proofs, so the obligations cost $2 \cdot 94{,}951 = 189{,}902$ Processor
rows, and the two evaluations of the AIR that $V_2$ drops cost
$2 \cdot 48{,}578 = 97{,}156$. **The cheaper verifier still loses on
Processor rows.** On OpStack rows it is about even:
$2 \cdot 71{,}502 = 143{,}004$ against $2 \cdot 75{,}097 = 150{,}194$. These two sums leave out the PLONK verifier
in $V_2$ itself, which does not exist yet.

**Prover.** The prover of $\pi_{j+1}$ commits to four more tuples on $D$.
Their base-field columns: $W$ six columns in $\mathbb{E}$ for $k = 2$, so 18;
$(z, s)$ 6; $t$ 3; $\mathsf{P}$ nine columns in $\mathbb{F}$, so 9, or 27 as
the obligation format stores them in $\mathbb{E}$ (open item 5). Today the
trees on $D$ hold 385 main and $3 \cdot 96 = 288$ auxiliary base-field
columns, besides the quotient segments. Each new Merkle tree on
$|D| = 2^{22}$ leaves holds $2^{23}$ digests of 40 bytes, 335,544,320 bytes;
four hold 1.34 GB. The frugal path peaks at 7.10 GB in row 14 of
`reports/2026-12-23-univariate-relativity.md`. Whether the four trees are
alive at that peak is not measured (open item 3).

**Proof size.** The memory holding the proof and its hints, which the test
prints, grows from 80,088 to 97,024 words with the four obligations, in
`profiles/obligations-new-dy+m-k2.txt`: 16,936 words at depth 15. The
authentication paths grow with the depth.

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
- **Permutation.** As in PLONK, about $3kn/|\mathbb{E}|$ for $\beta$ and
  $\gamma$.
- **Batching with $\lambda$.** $k + 5$ constraint polynomials, $(k + 4)/|\mathbb{E}|$.
- **The identity at $\zeta$.** Degree about $4 d_y$, so about
  $2^{21}/|\mathbb{E}|$ at the workload.

With $|\mathbb{E}| \approx 2^{192}$, all terms together with a factor
$\ell^3$ stay below $2^{-150}$ for any list size the chapter Soundness
admits. The relation that $\pi_{j+1}$ attests grows: $V_2$ accepts the inner
proofs only if the AIR relation holds for both inputs, up to these errors and
those of the obligations.

## Completeness

The honest prover fails only if a factor $w + \beta\sigma + \gamma$ of the
permutation accumulator vanishes, at most $3kn \cdot 2/|\mathbb{E}|$ over
$\beta$ and $\gamma$, or if $\zeta$ or $\zeta\omega$ lies in $H$ or $D$,
which sampling outside $\mathbb{F}$ excludes. The chapter Completeness gains
the first term, or $V_2$ squeezes $\beta, \gamma$ again until no factor
vanishes, as it does for other challenges.

## Zero-Knowledge

The outer proof reveals each committed tuple at every first-round query of
$\pi_{j+1}$ and at the points of its obligation. The wires hold values
computed from the inner proofs, which are secret input of $V_2$. So $W$, $z$ and
$s$ get random multiples of $X^n - 1$ of degree at least the number of
revealed evaluations, as PLONK and the trace randomizers of Triton VM do.
$t$ cannot be blinded that way; PLONK splits it into pieces with random
offsets that cancel, and the pieces would share the root of $t$. The chapter
Zero-Knowledge needs a section for this.

## Alternatives Considered

- **Inputs through PLONK's polynomial of public inputs.** No accumulator
  $s$, but $V_2$ evaluates $\sum_i x_i L_i(\zeta)$ over about $2 \cdot 1033$
  inputs, an inversion and a few multiplications per input, instead of about
  690 executions of `x_horner3`.
- **Copies stacked**: copy $j$ in rows $j n, \ldots, (j+1) n - 1$ of the
  same $a, b, c$. Six polynomials for any $k$, but $\mathsf{P}$, its root and
  $n$ depend on $k$. The driver chose side by side.
- **Custom gates**, such as a Horner gate that reads the next row: fewer
  rows of $\mathcal{C}$, but rows cost almost nothing here, and a rotation of
  the wires adds the point $\zeta\omega$ to their obligation.

## Open Items

1. Locators in the PLONK paper for the permutation argument, the protocol,
   and the blinding of $t$, checked against the linked version.
2. The verifier of direct obligations in tasm-lib is cheaper (section
   [A Cheaper Verifier of Obligations](#a-cheaper-verifier-of-obligations)),
   but with it the design still loses on Processor rows (section
   [Expected Effect](#expected-effect-on-the-metrics)).
3. The prover's memory for the four trees: whether they are held at the
   peak, and whether the frugal path can drop and rebuild them.
4. The zero-knowledge argument for $t$ and the degrees of the blinding.
5. Obligations on columns in $\mathbb{F}$: $\mathsf{P}$ has nine base-field
   columns, which the obligation format stores as nine elements of
   $\mathbb{E}$, 27 words per row instead of 9.

## Questions for the Driver

1. Answered: six committed polynomials for one evaluation, $3k + 3$ for $k$.
2. Answered: the copies lie side by side.
3. Should the cheaper verifier of direct obligations go on as its own
   change? It benefits every use of obligations.
