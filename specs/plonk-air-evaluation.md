# PLONK for the Evaluation of the AIR

*Exploratory draft of 2026-12-25, for idea I19.* Implemented are the checks
of $V_2$ at $\zeta$ and three measuring tools (section
[Measurements](#measurements)); the circuit and its prover are not. Section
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
| $\mu_a, \mu_b, \mu_c, \delta$ | Elements of $\mathbb{F}^\times$ such that the $3k$ elements $\mu_w \delta^j$ lie in distinct cosets of $H$: $1, 7, 7^2, 7^3$, for the generator 7 of $\mathbb{F}^\times$ |
| $z$, $s$ | The permutation accumulator and the input accumulator |
| $Z$ | The tuple of $z$, $s$ and the six quotients $t_G, t_{z,0}, t_{z,1}, t_{s,0}, t_{s,1}, t_{s,2}$ |
| $\mathsf{P}$ | The tuple of the nine fixed polynomials $q_M, q_L, q_R, q_O, q_C, q_\mathsf{in}, \sigma_a, \sigma_b, \sigma_c$ |
| $\beta, \gamma, r, \zeta$ | The challenges of the IOP, all in $\mathbb{E}$ |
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
the committed polynomials are the $3k$ wires and the eight of $Z$
(section [The IOP](#the-iop)).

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
2. **Accumulators and quotients.** The prover commits to the tuple
   $Z := (z, s, t_G, t_{z,0}, t_{z,1}, t_{s,0}, t_{s,1}, t_{s,2})$ under
   one root. $V_2$ absorbs it and squeezes
   $\zeta \in \mathbb{E} \setminus \mathbb{F}$.
   - $z$ is the permutation accumulator of PLONK over the $3k$ wires, with
     $z(\omega^0) = 1$ and
     $z(\omega x) \prod_{j, w} (w_j(x) + \beta \delta^j \sigma_w(x) + \gamma) = z(x) \prod_{j, w} (w_j(x) + \beta \mu_w \delta^j x + \gamma)$
     for $j < k$ and $w \in \{a, b, c\}$.
   - $s$ is the *input accumulator*: $s(\omega^0) = 0$, and for every row
     $x \neq \omega^{n-1}$,
     $s(\omega x) = s(x) + q_\mathsf{in}(x)\bigl((r^3 - 1) s(x) + \sum_{j<k} r^{Nj} (r^2 a_j(x) + r b_j(x) + c_j(x))\bigr)$,
     where $N$ is the number of inputs of one copy. Let
     $x_{j,0}, \ldots, x_{j,N-1}$ be the inputs of copy $j$, followed by
     zeros up to $3m$ for $m = \lceil N/3 \rceil$ input rows; input row
     $i < m$ holds $x_{j,3(m-1-i)+2}$, $x_{j,3(m-1-i)+1}$ and
     $x_{j,3(m-1-i)}$ in $a_j$, $b_j$ and $c_j$. Then
     $s(\omega^{n-1}) = \sum_{j<k} r^{Nj} \sum_{t<N} x_{j,t} r^t$, the
     value of Horner's rule at $r$ over the inputs of all copies one after
     the other, and $s(\omega^{n-1}) = v$ ties it to the value $v$ that $V_2$
     computes from the inputs it knows.
   - The six constraint polynomials, each of which must vanish on $H$:
     $C_G := \sum_{j<k} r^j G_j$ (the gates of all copies, batched with $r$),
     $C_{z,0} := L_0 (z - 1)$, $C_{z,1}$ the step of $z$ above as a
     difference, $C_{s,0} := L_0\, s$, $C_{s,1}$ the step of $s$ above as a
     difference times $X - \omega^{n-1}$, and
     $C_{s,2} := L_{n-1} (s - v)$. Each quotient is
     $t_C := C / (X^n - 1)$.
3. **Values.** The prover sends $W$, $Z$ and $\mathsf{P}$ at $\zeta$, and
   $Z$ at $\zeta\omega$. $V_2$ computes $v$ with `x_horner3`, one step per
   three inputs, over the inputs of copy $k-1$ down to copy 0, and $r^N$,
   $L_0(\zeta)$, $L_{n-1}(\zeta)$ and $\zeta^n - 1$, and checks
   $C(\zeta) = t_C(\zeta) (\zeta^n - 1)$ for each of the six constraints.
4. **Obligations.** $V_2$ writes three evaluation obligations with
   `write_pcs`: $W$ at $\zeta$, $Z$ at $\zeta$ and $\zeta\omega$, and
   $\mathsf{P}$ at $\zeta$, with the values of step 3. The
   proof $\pi_{j+1}$ of $V_2$ decides them, and the verifier of $\pi_{j+1}$
   checks them as part of its low-degree test. The obligations therefore do
   not propagate: each proof carries the three obligations of its own PLONK
   proof, and those of the inner proofs are decided already.

**Commitments.** The prover commits to $3k + 8$ polynomials, $W$ and $Z$,
14 for $k = 2$, under two roots, one per round. The nine polynomials of
$\mathsf{P}$ are fixed, under a third root that is a constant of $V_2$. The
cost of the verifier grows with the number of roots, one Merkle tree each,
not with the number of polynomials: a polynomial adds one entry to a row,
a root adds a leaf hash and an authentication path at every query
(section [Measurements](#measurements)). So the quotients go one per
constraint into $Z$, where PLONK batches them with a challenge $\lambda$
into one quotient $t$ under a third root of its own. $\beta$, $\gamma$ and
$r$ must follow the wires, so $W$ and $Z$ cannot share a root. The gate
constraints contain only $W$ and $\mathsf{P}$, which are fixed before $r$, so
$r$ can batch them. PLONK's opening proofs are replaced by the obligations,
and its split of quotients into pieces of degree $n$ is not needed, since an
obligation may have any degree bound up to $d_y$ plus its number of points.

**Degree bounds.** Every obligation declares the degree bound $d_y + m$, for
$m$ its number of points. Its quotient then has degree bound exactly $d_y$,
and its degree correction is the identity. PLONK needs only that the
identities of step 3 are polynomial identities of bounded degree; a bound of
about $(3k + 1) d_y$ instead of about $(3k + 1) n$ changes the error of each
from about $7 \cdot 2^{14}/|\mathbb{E}|$ to about $7 \cdot 2^{22}/|\mathbb{E}|$
for $k = 2$.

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
- The Rust side computes $\mathsf{P}$ for given $|D|$, and its root, once
  per process; with the copies side by side, $\mathsf{P}$ does not depend on
  $k$. The tasm generator of $V_2$ reads the root from there when it builds
  the program, as it reads other constants of triton-vm. It costs a
  low-degree extension of nine columns onto $D$ and one Merkle tree.
- The verifier code in tasm does not depend on the circuit except through
  $n$, the number of inputs, the root of $\mathsf{P}$, and the layout of the
  input in memory. All four are generated.

A change of the AIR also changes the input $\mathbf{x}(\pi)$ when it adds or
removes columns or challenges, and that changes $n$ and the number of
`x_horner3` steps; both come from the same constants.

## Measurements

Three tools, on the branches `plonk-air-evaluation` of triton-vm and tasm-lib:

- triton-vm, example `air_circuit_size` of `triton-constraint-builder`:
  counts the nodes of the multicircuit after degree lowering, by kind. The
  table of section [The Circuit](#the-circuit) comes from it.
- tasm-lib, test `profile_plonk_shaped_direct_obligations` (ignored by
  default): proves a program that writes direct obligations of the shapes
  of step 4, and the same program writing to standard output instead, and
  prints the VM profile of the tasm verifier on both. The obligations
  declare the degree bound $d_y$, or $d_y + m$ with the environment variable
  `DEGREE_PLUS_M` set. With `COPIES` set to $k$, the wire tuple has width
  $3k$. Without `TREES`, there are four tuples, $W$, $(z, s)$, $t$ and
  $\mathsf{P}$, of widths $3k, 2, 1, 9$; with `TREES=3`, three, $W$, $Z$ and
  $\mathsf{P}$, of widths $3k, 8, 9$. The tuples are at $\zeta$, and
  $(z, s)$ or $Z$ also at a second point. The proof has $\log_2 |D| = 15$ and
  84 first-round queries.
- tasm-lib, snippet `PlonkChecks` (commit 7e7956f1), the checks of $V_2$
  for $k = 2$: steps 1 to 4 of section [The IOP](#the-iop) on the side of
  $V_2$. Its tests check that honest values pass and give the obligations
  that `Obligation::stream` encodes, and that each value that a check reads
  and each of four inputs, when changed, makes it fail. The ignored test
  `profile_plonk_checks` prints its profile for $N = 1033$ inputs per copy,
  in `profiles/plonk-checks-k2.txt`.

The outputs are in `profiles/` of this repository, which Git ignores.
`profiles/obligation_cost.py <file>` subtracts the profile without
obligations from the profile with them, per subroutine. Its rows, per
verification, all Processor rows except the last three columns:

| File `obligations-…` | tasm-lib commit | `obligation_rounds` | `…_openings` | `…_term_all` | Total Processor | Total OpStack | Total Hash |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `old-dy.txt` ($k = 1$, $d_y$, 4 trees, distinct points) | `e2a5acd6` | 9,283 | 78,643 | 141,540 | 229,550 | 201,656 | 35,628 |
| `new-dy+m-k2.txt` (distinct points) | `42e390a0` | 10,929 | 33,394 | 46,620 | 90,247 | 71,502 | 36,023 |
| `grouped-dy+m-k2.txt` | `e82c1864` | 12,160 | 43,449 | 9,576 | 64,881 | 53,552 | 36,126 |
| `grouped-dy+m-k2-3trees.txt` | `e82c1864` | 10,734 | 36,367 | 9,576 | 57,541 | 46,702 | 28,597 |
| `leafw-dy+m-k2-3trees.txt` | `2f875a4c` | 10,734 | 29,987 | 9,576 | 51,161 | 44,344 | 28,597 |
| `fixed-dy+m-k2-3trees.txt` | `03f3e1ab` | 7,085 | 29,987 | 9,576 | 47,512 | 40,182 | 28,597 |
| `final-dy+m-k2-4trees.txt` | `0db133d7` | 8,047 | 36,482 | 8,820 | 53,045 | 44,980 | 36,126 |
| `final-dy+m-k2-3trees.txt` | `0db133d7` | 7,085 | 29,987 | 8,820 | **46,756** | 39,510 | 28,597 |

Rows without a note have $k = 2$, the degree bound $d_y + m$, and the points
of the design: all tuples at $\zeta$, the second tuple also at $\zeta\omega$.
The commits are on the branch `plonk-air-evaluation`; section
[A Cheaper Verifier of Obligations](#a-cheaper-verifier-of-obligations)
names what each changes.

**What the design replaces.** Per inner proof, $V_2$ drops these rows of
profile 14 of the report of idea I5 (`profiles/14-vm.md` of the relativity
worktree):

| Row | Processor | OpStack | Ram |
| :--- | ---: | ---: | ---: |
| `master_table_air_constraint_evaluation` | 48,578 | 75,097 | 30,777 |
| `master_table_divide_out_zerofiers` | 7,785 | 8,995 | 5,640 |
| less its `zerofiers_inverse`, which $V_2$ keeps for the input | −277 | −239 | −15 |
| `array_horner_of_625_xfes` | 225 | 29 | 1,887 |
| Sum | **56,311** | 83,882 | 38,289 |

## A Cheaper Verifier of Obligations

The changes to `tasm-lib:tasm-lib/src/verifier/obligations.rs` keep the
protocol and the transcript, and change how the tasm verifier computes.

- **`b188e419`, the term of a column.** For a column with weight $\kappa$,
  combination challenge $\tau$, points $x_i$ with barycentric weights $w_i$
  and combined values $V_i$, the snippet computes once, after the last
  challenge, $c_{i,l} := \kappa w_i \tau^l$ and $n_i := -\kappa w_i V_i$.
  Per query, the term of the column is
  $G \cdot \sum_i (\sum_l c_{i,l} u_l + n_i)/(x - x_i)$, with one
  `xx_dot_step` per entry $u_l$ of the opened row, and without $G$ when its
  exponent is 1, which the degree bound $d_y + m$ gives.
- **`b188e419`, the hashing of opened rows** in one loop per remainder of
  the row length modulo the rate, instead of the generic `hash_varlen`.
- **`e82c1864`, the terms by point.** If every column has exponent 1, the
  openings add $\sum_l c_{i,l} u_{q,l}$ for every query $q$ into one array
  $A_p$ per distinct point $p$, starting from $N_p = \sum_{x_i = p} n_i$, and
  the main loop adds $A_p[q]/(x - p)$ per distinct point: one inversion per
  point and query, instead of a term per column and point.
- **`2f875a4c`, loops by width** for rows of up to ten columns, with the
  number of chunks fixed per loop and the padding pushed from the stack.
- **`03f3e1ab`, work that proofs without rounds do not need.** The
  tables of queries and out-of-domain points are written only when an
  obligation gets a round, and $x^{|L|}$ is computed only for points in the
  base field, since $L$ lies in the base field.
- **`0db133d7`, the state of the main loop's group loop on the stack.**

The test `direct_obligations_of_every_row_length_modulo_the_rate` checks
widths 1 to 11, with shared points and two-point columns, in both verifiers,
that a changed opened value fails at the root check (error 713), and that a
changed value of an obligation is rejected. The agreement proof,
`tasm-lib:tasm-lib/src/verifier/agreement.md`, says why the computations
agree with the Rust verifier.

**Where the 46,756 rows go**, from `profiles/obligations-final-dy+m-k2-3trees.txt`:

| Part | Processor |
| :--- | ---: |
| `open_small`: hashing and authenticating $3 \cdot 84$ rows | 19,671, of which `traverse` 7,560 |
| `dot_column`: the dot products of the rows, 4 passes of 84 rows | 9,259 |
| `term_all`: 2 groups at 84 queries | 8,820 |
| `obligation_rounds`: setup, plan, direct batch, coefficients, groups | 7,085 |

`traverse` is $3 \cdot 84 \cdot 15 \cdot 2 = 7{,}560$ rows: two instructions
per level of a tree of depth 15.

## Expected Effect on the Metrics

At the workload, the trees have depth 22 instead of 15. Only the
authentication paths grow: `traverse` by $3 \cdot 84 \cdot 7 \cdot 2 = 3{,}528$
Processor rows, and the Hash table by $3 \cdot 84 \cdot 7 \cdot 6 = 10{,}584$
rows of `merkle_step`. Per inner proof:

| Table | Obligations at depth 22 | Rows dropped | Difference |
| :--- | ---: | ---: | ---: |
| Processor | $46{,}756 + 3{,}528 = 50{,}284$ | 56,311 | −6,027 |
| OpStack | 39,510 | 83,882 | −44,372 |
| Ram | 28,191 | 38,289 | −10,098 |
| Hash | $28{,}597 + 10{,}584 = 39{,}181$ | 0 | +39,181 |

$V_2$ verifies two inner proofs and runs `PlonkChecks` once, row
`tasmlib_verifier_plonk_checks` of `profiles/plonk-checks-k2.txt`. Of its
1,702 Processor rows, $2 \cdot 344 = 688$ are `x_horner3`, one per three
inputs, since $1033 = 3 \cdot 344 + 1$. Per run of $V_2$:

| Table | Two inner proofs | `PlonkChecks` | Difference |
| :--- | ---: | ---: | ---: |
| Processor | $2 \cdot (-6{,}027) = -12{,}054$ | 1,702 | −10,352 |
| OpStack | $2 \cdot (-44{,}372) = -88{,}744$ | 1,699 | −87,045 |
| Ram | $2 \cdot (-10{,}098) = -20{,}196$ | 6,741 | −13,455 |
| Hash | $2 \cdot 39{,}181 = 78{,}362$ | 37 | +78,399 |

The Ram rows of `PlonkChecks` are mostly the 9 words that each `x_horner3`
reads, $688 \cdot 9 = 6{,}192$. Its Hash rows are the sponge; the rest of the
Hash column of that profile, 1,518 rows, hashes the test program. The
snippet takes the inputs of each copy as one region of memory; the input of
an inner verifier lies in several, and each further region costs at most
$3 + 2 \cdot 12 = 27$ Processor rows for the pointer and the up to two
inputs beyond a multiple of 3.

**The workload.** Rows 13 and 14 of the table of the machine in
`reports/2026-12-23-univariate-relativity.md` measure the workload before
and after univariate relativity. The last column adds the differences above
to row 14; it is computed, not measured.

| Table | Before relativity (row 13) | Relativity (row 14) | Relativity and PLONK |
| :--- | ---: | ---: | ---: |
| Processor | 506,654 | 508,364 | $508{,}364 - 10{,}352 = 498{,}012$ |
| OpStack | 518,183 | 521,703 | $521{,}703 - 87{,}045 = 434{,}658$ |
| Ram | 397,742 | 403,006 | $403{,}006 - 13{,}455 = 389{,}551$ |
| JumpStack | 506,654 | 508,364 | $498{,}012$, as Processor |
| Hash | 277,286 | 284,498 | $284{,}498 + 78{,}399 = 362{,}897$ |
| Maximal row count | 518,183 | 521,703 | 498,012 |

The maximal row count falls by $518{,}183 - 498{,}012 = 20{,}171$ against
the predecessor of relativity, and the largest table becomes the Processor
Table instead of the OpStack Table. The padded height stays $2^{19}$. The
Program table, the proof size and the prover are not in this table:
the code of `PlonkChecks` and the obligation verifier replaces that of the
evaluation of the AIR, which is not measured, and the outer proof carries
the openings of three more trees.
The change of the Program table, the code of `PlonkChecks` and the
obligation verifier against that of the evaluation of the AIR, is not
measured.

**Prover.** The prover of $\pi_{j+1}$ commits to three more tuples on $D$.
Their base-field columns: $W$ six columns in $\mathbb{E}$ for $k = 2$, so
18; $Z$ eight, so 24; $\mathsf{P}$ nine columns in $\mathbb{F}$, so 9, or 27
as the obligation format stores them in $\mathbb{E}$ (open item 5). Today
the trees on $D$ hold 385 main and $3 \cdot 96 = 288$ auxiliary base-field
columns, besides the quotient segments. Each new Merkle tree on
$|D| = 2^{22}$ leaves holds $2^{23}$ digests of 40 bytes, 335,544,320 bytes;
three hold 1.01 GB. The frugal path peaks at 7.10 GB in row 14 of
`reports/2026-12-23-univariate-relativity.md`. Whether the three trees are
alive at that peak is not measured (open item 3).

**Proof size.** The memory holding the proof and its hints, which the test
prints, grows from 79,683 to 95,210 words with the three obligations, in
`profiles/obligations-final-dy+m-k2-3trees.txt`: 15,527 words at depth 15.
The authentication paths grow with the depth.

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
- **Batching the gates with $r$.** $k$ gate polynomials, $(k - 1)/|\mathbb{E}|$; $r$ is sampled after $W$.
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
The quotients cannot be blinded that way; PLONK splits its quotient into
pieces with random offsets that cancel, and here the pieces would share the
root of $Z$. The chapter
Zero-Knowledge needs a section for this.

## Alternatives Considered

- **Inputs through PLONK's polynomial of public inputs.** No accumulator
  $s$, but $V_2$ evaluates $\sum_i x_i L_i(\zeta)$ over about $2 \cdot 1033$
  inputs, an inversion and a few multiplications per input, instead of about
  690 executions of `x_horner3`.
- **Copies stacked**: copy $j$ in rows $j n, \ldots, (j+1) n - 1$ of the
  same $a, b, c$. Six polynomials for any $k$, but $\mathsf{P}$, its root and
  $n$ depend on $k$. The driver chose side by side.
- **One quotient $t$ batched with $\lambda$, as in PLONK**: five fewer
  columns in total, but a third root and round. A root costs a leaf hash and
  an authentication path at every query: 53,045 against 46,756 Processor
  rows at depth 15 (`obligations-final-dy+m-k2-{4,3}trees.txt`).
- **Custom gates**, such as a Horner gate that reads the next row: fewer
  rows of $\mathcal{C}$, but rows cost almost nothing here, and a rotation of
  the wires adds the point $\zeta\omega$ to their obligation.

## Open Items

1. Locators in the PLONK paper for the permutation argument, the protocol,
   and the blinding of the quotient, checked against the linked version.
2. The circuit and its prover: the third backend of section
   [Changes of the AIR](#changes-of-the-air), and a proof of $V_2$ with the
   obligations, to measure the prover.
3. The prover's memory for the three trees: whether they are held at the
   peak, and whether the frugal path can drop and rebuild them.
4. The zero-knowledge argument for the quotients and the degrees of the blinding.
5. Obligations on columns in $\mathbb{F}$: $\mathsf{P}$ has nine base-field
   columns, which the obligation format stores as nine elements of
   $\mathbb{E}$, 27 words per row instead of 9.

## Questions for the Driver

1. Answered: six committed polynomials for one evaluation, $3k + 3$ for $k$.
2. Answered: the copies lie side by side.
3. Should the cheaper verifier of direct obligations go on as its own
   change? It benefits every use of obligations.
