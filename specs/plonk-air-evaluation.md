# PLONK for the Evaluation of the AIR

*Specification of idea I19, 2026-12-26.* Implemented on the branches
`autoresearch-plonk-air-evaluation` of triton-vm, tasm-lib and this repository (section
[Implementation](#implementation)). The proof of soundness, the bound on the
completeness error and the argument for zero-knowledge are in the
documentation of tasm-lib's module `verifier::plonk`,
`tasm-lib:tasm-lib/src/verifier/plonk.md`; this page summarizes them.
Section [Open Items](#open-items) lists what is not settled.

**Status: passed** (section [Measured Result](#measured-result)). The
proof of $V_2$ has padded height $2^{18}$ instead of $2^{19}$, and the change
improves the prover times by 46.38 % and 45.08 % and the peak memories by
43.12 % and 29.53 %; the proof size grows by 21.50 %. A first implementation
at padded height $2^{19}$ degraded the prover and went back to step 3;
section [Padded Height 2^18](#padded-height-218) lists what this change adds
to it.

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
- the challenges of round 2, 65 elements;
- the quotient weight $\alpha$;
- the inverses of the four zerofiers (initial, consistency, transition,
  terminal) at $z$;
- the out-of-domain value $Q$ of the quotient, which the verifier computes
  from the out-of-domain quotient segments.

Call this list of 1,033 elements the *input* $\mathbf{x}(\pi)$ of $\pi$.
The counts are `MasterMainTable::NUM_COLUMNS`, `MasterAuxTable::NUM_COLUMNS`
and `Challenges::COUNT` at the branch, as `air_inputs.rs` uses them. The *AIR relation*
holds for $\mathbf{x}$ if

$$ \sum_{c < 625} \alpha^{c} \, C_c(\text{rows}, \text{challenges}) \, Z^{-1}_{\mathsf{type}(c)} = Q , $$

where $C_0, \ldots, C_{624}$ are the constraints of the AIR after degree
lowering, in the order of `MasterAuxTable`'s evaluation functions (initial,
consistency, transition, terminal), and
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
`lower_to_target_degree_through_substitutions`. The build script writes that
multicircuit as the static list `triton_vm::air_circuit::AIR_CIRCUIT` of nodes
in static single-assignment form, and `tasm-lib`'s `plonk::prover::Circuit`
compiles the list into gates.

**Gates.** Each row of $\mathcal{C}$ is one gate of PLONK,

$$ q_M a b + q_L a + q_R b + q_O c + q_C = 0 , $$

with selectors in $\mathbb{F}$. Each node becomes an affine form
$\kappa v + c$ of at most one variable $v$, with $\kappa, c \in \mathbb{F}$.
A sum or a product with a constant, and a sum of two forms of the same
variable, give a new form and no gate. A sum of two forms of distinct
variables, and a product of two forms that both have a variable, give one
gate, whose output is a new variable. The multicircuit has no constant in
$\mathbb{E} \setminus \mathbb{F}$, so all selectors lie in $\mathbb{F}$.
The sum with the powers of $\alpha$ is Horner's rule at $\alpha$ within each
type of constraint, two gates per constraint, then a product with the
inverse zerofier of the type and with $\alpha^{s_T}$, for $s_T$ the index of
the first constraint of type $T$. The last two gates state that the result is
0 and that a variable *zero* is 0.

**Inputs.** The first $m = 345$ rows hold the $N' = 1034$ inputs: the
input of the AIR relation followed by the *blinder* of section
[Zero-Knowledge](#zero-knowledge), three elements per row in $a$, $b$ and
$c$, with $q_\mathsf{in} = 1$ and all gate selectors 0. The input is laid
out in the order in which it lies in the memory of the recursive verifier,
so that the verifier can process it with `x_horner3`. The one cell beyond
the inputs holds the variable zero. Without it, that cell would be free, and
its term $r^{N' j + N'}$ in the input accumulator would be the term of input
0 of copy $j + 1$: a prover could change that input and cancel the
difference in the free cell.

**Size.** The test `gates_and_wiring_hold_on_random_inputs_that_satisfy_nothing`
of `tasm-lib:tasm-lib/src/verifier/plonk/prover.rs` prints: 345 input rows and
7,947 gates, 8,292 rows, so $n = 2^{14}$. The test
`print_size_of_air_circuit` of `triton-vm:triton-vm/src/air_circuit.rs`
counts the nodes of `AIR_CIRCUIT`: 9,562 nodes, of which 4,259 additions,
4,051 multiplications, 190 constants in $\mathbb{F}$, 106 challenges and 956
columns of the out-of-domain rows; the 625 constraints split into 89
initial, 97 consistency, 415 transition and 24 terminal constraints. The
number of rows hardly matters for cost, since every committed word lives on
$D$ (section [Expected Effect on the Metrics](#expected-effect-on-the-metrics)).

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
of absorbing about $2 \cdot 1033$ elements of $\mathbb{E}$. The sponge then
absorbs the blinders $b_0, b_1$ of the two copies, which the prover supplies
in memory, so that they are fixed before $r$.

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
     $s(\omega x) = s(x) + q_\mathsf{in}(x)\bigl((r^3 - 1) s(x) + \sum_{j<k} r^{N'j} (r^2 a_j(x) + r b_j(x) + c_j(x))\bigr)$,
     where $N' = 1034$ is the number of inputs of one copy, the input of
     the AIR relation and the blinder $b_j$. Let
     $x_{j,0}, \ldots, x_{j,N'-1}$ be the inputs of copy $j$, followed by
     the variable zero up to $3m$ for $m = \lceil N'/3 \rceil$ input rows;
     input row $i < m$ holds $x_{j,3(m-1-i)+2}$, $x_{j,3(m-1-i)+1}$ and
     $x_{j,3(m-1-i)}$ in $a_j$, $b_j$ and $c_j$. Then
     $s(\omega^{n-1}) = \sum_{j<k} r^{N'j} \sum_{t<N'} x_{j,t} r^t$, the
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
   three inputs, over the inputs of copy $k-1$ down to copy 0, and $r^{N'}$,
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

**Degree bounds.** Every obligation declares the degree bound $d_y$. Its
quotient, for $m$ points, has degree bound $d_y - m$, and the obligation
verifier corrects it to $d_y$ with the factor $G(\psi x, m + 1)$. The degree
bound $d_y + m$ would make that factor 1, but leaves the witnesses without a
list bound in the proven regime at padded height $2^{19}$ (section
[Soundness](#soundness)). PLONK needs only that the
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

- `CircuitBackend::air_circuit_code` of `triton-constraint-builder` writes
  the multicircuit as a list of nodes, and `triton-vm/build.rs` writes it
  next to `evaluate_constraints.rs` and `tasm_constraints.rs`, as
  `AIR_CIRCUIT`. A test of `air_circuit.rs` evaluates it on random rows and
  compares it with `MasterAuxTable`'s evaluation functions.
- `plonk::prover::Circuit::new` of tasm-lib compiles `AIR_CIRCUIT` into the
  gates, the wiring and the input layout of $\mathcal{C}$, and
  `plonk::prover::fixed_root` computes the root of $\mathsf{P}$ for given
  $|D|$; with the copies side by side, $\mathsf{P}$ does not depend on $k$.
  The harness computes both once per process (`programs::plonk`), which costs
  a low-degree extension of nine columns onto $D$ and one Merkle tree, and
  builds $V_2$ with the root.
- The verifier code in tasm does not depend on the circuit except through
  $n$, the number of inputs, the root of $\mathsf{P}$, and the layout of the
  input in memory. All four are generated.

A change of the AIR also changes the input $\mathbf{x}(\pi)$ when it adds or
removes columns or challenges, and that changes $n$ and the number of
`x_horner3` steps; both come from the same constants.

## Measurements

The design was chosen with the following tools, before the circuit and its
prover existed. The commits named in this section and the next lie on the
branch `plonk-air-evaluation-exploration` of tasm-lib, which was not
published; the test `profile_plonk_shaped_direct_obligations` and the
snippet `PlonkChecks` are on `plonk-air-evaluation` as well, and the cheaper
verifier of obligations is the change of its own pull request. The
measurement of the implementation is in the report of section
[Implementation](#implementation).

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
- tasm-lib, snippet `PlonkChecks` (commit 7e7956f1, before the records
  and the blinders), the checks of $V_2$ for $k = 2$: steps 1 to 4 of section [The IOP](#the-iop) on the side of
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
as the obligation format stores them in $\mathbb{E}$ (open item 4). Today
the trees on $D$ hold 385 main and $3 \cdot 96 = 288$ auxiliary base-field
columns, besides the quotient segments. Each new Merkle tree on
$|D| = 2^{22}$ leaves holds $2^{23}$ digests of 40 bytes, 335,544,320 bytes;
three hold 1.01 GB. The frugal path peaks at 7.10 GB in row 14 of
`reports/2026-12-23-univariate-relativity.md`. Row 20 of section
[At Padded Height 2^19](#at-padded-height-219) measures them.

**Proof size.** The memory holding the proof and its hints, which the test
prints, grows from 79,683 to 95,210 words with the three obligations, in
`profiles/obligations-final-dy+m-k2-3trees.txt`: 15,527 words at depth 15.
The authentication paths grow with the depth.

## Soundness

The documentation of tasm-lib's module `verifier::plonk` proves it; this is
its statement. Suppose $V_2$ halts, the three obligations it writes hold at
the radius $\delta$ of the chapter Obligation Soundness, and the prover has
found no collision of Tip5. Then both inputs satisfy the AIR relation,
except with probability $\varepsilon_1$ over $\beta, \gamma, r$ and
$\varepsilon_2$ over $\zeta$:

$$ \varepsilon_1 = \ell_W \frac{6Kn + (K - 1) + (3mK - 1)}{|\mathbb{E}|} , \qquad \varepsilon_2 = \ell_W \ell_Z \frac{7 d_y - 13}{|\mathbb{E}|} . $$

$\ell_W$ and $\ell_Z$ bound the tuples of polynomials of degree less than
$d_y - 1$ and $d_y$, the degree bounds of the obligations of $W$ and $Z$,
that agree with the committed words on a $1 - \delta$ fraction of $D$. These
lists are fixed when the roots are, before the challenges; the witnesses of
the obligations lie in them. The fixed tuple $\mathsf{P}$ has one witness.
The terms of $\varepsilon_1$ are the wiring ($6Kn$), the batching of the
gates with $r$ ($K - 1$), and the binding of the inputs ($3mK - 1$).

At padded height $2^{18}$, $K = 2$, $n = 2^{16}$, $m = 3165$,
$|D| = 2^{21}$ and $d_y = 2^{19}$. The STIR optimization of
`triton-vm:triton-vm/src/stark/soundness_doc.rs` chooses $\eta = 2^{-20}$ in
the proven and $\eta = 2^{-4.10}$ in the conjectured regime. Section
*Soundness* of `plonk.md` computes:

| Regime | $\log_2 \ell_W$ | $\log_2 \ell_Z$ | $\log_2 \varepsilon_1$ | $\log_2 \varepsilon_2$ | $\log_2 \varepsilon_\mathsf{rbr}$ of the proof of $V_2$ |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Proven | 17.42 | 18.00 | $-154.97$ | $-134.78$ | $-84.00$ |
| Conjectured | 19.06 | 19.06 | $-153.32$ | $-132.07$ | $-142.54$ |

The direct batch of the three obligations of $V_2$ adds $2^{-110.06}$ in the
proven and at most $2^{-146.77}$ in the conjectured regime to one round of the
proof of $V_2$, which leaves its round-by-round error unchanged.

In the proven regime, $\eta = 2/|D|$ leaves $A = |D|/2 + 1$ agreeing points,
and the Johnson-type bound gives the list sizes of the table. The chapter
Obligation Soundness requires $\eta > 2/|D|$, which $\eta = 2/|D|$ violates;
it uses the requirement only for $\delta < 1 - \sqrt{\rho}$, which holds for
$\eta = 2/|D|$ too (open item 5 of `plonk.md`). In the conjectured regime,
$\varepsilon_2$ exceeds the round-by-round error of the proof of $V_2$ by
10.47 bits (open item 4 of `plonk.md`).

The change to Triton VM's IOP is the leaf layout of section
[Padded Height 2^18](#padded-height-218), which raises the degree of the
curve in $\mu$ of Round 4 from 481 to 485. The proven security level stays
81.54; the conjectured one falls from 135.50 to 135.23 at $N = 2^{28}$
(chapter STIR Soundness; the report's section Soundness explains the 0.27
bits and the allowance).

## Completeness

The honest prover fails if a factor $w + \beta \delta^j \sigma_w + \gamma$ of
the permutation accumulator is 0, with probability at most $3kn/|\mathbb{E}|$;
$V_2$ inverts $\zeta - 1$ and $\zeta - \omega^{n-1}$, which fails with
probability at most $2/|\mathbb{E}|$; and the obligations are not well formed
if $\zeta \in \mathbb{F}$, with probability $1/p^2$. In total at most
$(3kn + 2)/|\mathbb{E}| + 1/p^2 < 2^{-127}$, so
$\log_2 \varepsilon_\mathsf{C}$ of Triton VM stays below $-80$.

## Zero-Knowledge

The proof of $V_2$ reveals, about the committed polynomials, the values of
the obligations, which are part of its claim, and the rows at its $t_0 = 84$
first-round queries. The prover adds to each wire, and to $z$ and $s$, a
multiple $b \cdot Z_H$ with $b$ uniform of degree less than 172. A wire is
revealed at most at $t_0 + 2$ points, and $z$ and $s$ at most at
$2t_0 + 3 = 171$ points, $x$ and $\omega x$ for the queries and $\zeta$,
$\zeta\omega$, $\zeta\omega^2$ (the quotients at $\zeta\omega$ read $z$ and
$s$ at $\zeta\omega^2$), all outside $H$, so their values there are uniform.
The one coefficient to spare keeps the rows that authentication paths hash,
but do not open, undetermined by the revealed values. The
quotients at a revealed point are functions of these values, of $\mathsf{P}$,
of the challenges, and, for $t_{s,2}$, of $v$. Without blinders, $s(\zeta)$
and $t_{s,2}(\zeta)$ in the claim would determine $v$, a function of the
secret inputs; each copy therefore takes one more input, a uniform blinder
$b_j$, absorbed before $r$, and $v$ holds $r^{N'-1} b_0 + r^{2N'-1} b_1$,
which makes it uniform. The chapter Zero-Knowledge of triton-vm does not
treat obligations; the argument assumes that the proof of $V_2$ reveals the
committed words of a direct obligation only at its first-round queries
(open item 5).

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

## Padded Height 2^18

The implementation at padded height $2^{19}$ (section
[At Padded Height 2^19](#at-padded-height-219)) lowers the rows of $V_2$
by 3.14 % but leaves its padded height at $2^{19}$, and the prover pays for
the obligations. At padded height $2^{18}$ the prover's work halves. The
following changes take $V_2$ there. All are part of this change.

1. **STIR and DEEP in the circuit.** $V_2$ also defers the leaf arithmetic
   of STIR and the DEEP check of both proofs to the PLONK circuit; the
   circuit of a key has the gates of the AIR and of these checks
   (tasm-lib `f43155d0`, `6b6fe5fe`; module `verifier::plonk::deferred`).
   The test `print_circuit_sizes` counts at most 39,658 rows per proof,
   so $n = 2^{16}$ for two proofs. The circuit depends on the padded height
   of the verified proof and on the shape of its obligations, the *key*;
   $\mathsf{P}$ has 9 columns if both keys are equal and 17 otherwise
   (`6547adfa`).
2. **One Lookup Argument between the Processor and Hash Tables** (triton-vm
   `5b11ac1f`) instead of two evaluation arguments: a permutation of Tip5 in
   hash mode has one row block in the Hash Table however often the program
   looks up its input. The nodes of a Merkle tree near its root, opened at
   many indices, are the common case.
3. **The instructions `x_absorb_horner3` and `b_absorb_horner10`**
   (triton-vm `09c848ed`, `6dc13c24`). Each absorbs 10 words into the
   sponge, folds them into a Horner accumulator as extension-field or
   base-field coefficients, and reads the next 10 words from secret input.
   A Merkle leaf of the main or auxiliary table is the hash of the row's
   words in the order these instructions read them, so that the verifier
   hashes an opened row and computes its batched value in one pass
   (`089954f8`; tasm-lib `69faf9a5`, `cbe4b5f9`, `966c80b7`); so is the leaf
   of an obligation (triton-vm `b12862bf`, tasm-lib `6f4f85e4`).
4. **A minimum padded height** (triton-vm `b295f420`): the prover pads a
   proof up to a given padded height, so that the obligations of $V_2$,
   whose domain the harness fixes for padded height $2^{18}$, are direct.
5. **One subroutine for the opened rows of every tree height** (tasm-lib
   `1ba82fd8`), which shortens the program.
6. **Tighter code in $V_2$** (tasm-lib `6547adfa`): Merkle paths in steps of
   four, the terminals of the evaluation arguments by `b_horner3`, and the
   pointers of STIR's deduplication loop on the stack.

The Processor rows of $V_2$ verifying two proofs of $V_2$ with obligations,
from the VM profiles in `profiles/` (which Git ignores) and row 5 of the
table of `avorai-k56`:

| After | Processor | Source |
| :--- | ---: | :--- |
| items 1, 2, 5 | 290,446 | `profiles/gates-v2.md` |
| item 3 for the obligations | 259,836 | `profiles/step4-v2.md` |
| the first three parts of item 6 | 236,294 | `profiles/items123-v2.md` |
| all items | 229,955 | row 5 |

The harness (commit `bad4652`) builds the circuit of each key and the table
of roots of $\mathsf{P}$, proves the PLONK proof in two passes, and fixes
the domain of the obligations for padded height $2^{18}$
(`PLONK_PADDED_HEIGHT`).

## Measured Result

Rows 4 to 6 of `measurements/avorai-k56.md`, on the machine `avorai-k56`,
with the harness `bad46529`: the predecessor of univariate relativity
(triton-vm `2792b852`, tasm-lib `4ebb4e27`, feature `proof-hints`) in rows
4 and 6, the candidate (`08dd89bc`, `d08fb219`, feature `precommit-fixed`;
`b12862bf` and `6547adfa` after the rebase onto I5's last commits) in row 5. The verdict is in
[reports/2026-12-28-plonk-2pow18.json](../reports/2026-12-28-plonk-2pow18.json),
the report in
[reports/2026-12-28-plonk-2pow18.md](../reports/2026-12-28-plonk-2pow18.md).

| Metric | Predecessor, mean | Candidate | Classification |
| :--- | ---: | ---: | :--- |
| Time, caching (s) | 30.96 | 16.60 | improves |
| Memory, caching (GB) | 28.41 | 16.16 | improves |
| Time, frugal (s) | 33.03 | 18.14 | improves |
| Memory, frugal (GB) | 7.01 | 4.94 | improves |
| Maximal row count | 518183 | 249965 | improves |
| Proof size (bytes) | 757408 | 920288 | degrades |

The chain of recursive proofs settles at padded height $2^{18}$
($2^{20}, 2^{18}, 2^{18}$), against $2^{19}$ for the predecessor. The Hash
Table is the tallest, 12,179 rows below $2^{18}$.

### At Padded Height 2^19

Rows 17 to 20 of `measurements/avorai-k48.md`, on the machine `avorai-k48`
(i9-12900K, 24 threads, Rayon 24, rustc 1.97.1), with the harness
`0a464992`. Rows 17 and 19 are the predecessor of univariate relativity
(triton-vm `2792b852`, tasm-lib `4ebb4e27`, feature `proof-hints`); row 18
the candidate (`59ec58e5`, `2032ce65`, feature `plonk-air`); row 20 the
candidate after the fix of the prover described below (`b6986b54`,
`cfa23be4`). The ratios are computed against the mean of rows 17 and 19.

| Metric | Row 17 | Row 19 | Row 18 | Ratio | Row 20 | Ratio |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Time, caching (s) | 30.40 | 31.23 | 46.10 | +49.6 % | 34.54 | +12.1 % |
| Memory, caching (GB) | 28.40 | 28.42 | 35.41 | +24.6 % | 32.06 | +12.8 % |
| Time, frugal (s) | 32.31 | 32.96 | 48.14 | +47.5 % | 36.68 | +12.4 % |
| Memory, frugal (GB) | 7.02 | 7.00 | 12.79 | +82.5 % | 9.71 | +38.5 % |
| Maximal row count | 518183 | 518183 | 501911 | −3.14 % | 501911 | −3.14 % |
| Proof size (bytes) | 757408 | 757408 | 958296 | +26.5 % | 963256 | +27.2 % |

The row count improves: the Processor and JumpStack Tables, now the
bottleneck at 501,911 rows, falls below the OpStack Table of the predecessor, 518,183; the padded
height stays $2^{19}$. Every other step of the prover costs the same on
both sides, by the prover profiles of rows 17 and 18. The difference is the
new step *obligations* of the prover of univariate relativity: 15.92 s and
6.3 GiB in row 18, which no earlier measurement ran, since the predecessor's
workload has no obligations. It hashed the $2^{22}$ rows of each witness on
one thread and copied the codewords and trees of the direct obligations.
triton-vm `5817f099`, on `univariate-relativity`, hashes them in parallel
without the copies. In row 20, the step takes 3.64 s and 2.1 GiB on the
frugal path, of which 3.04 s and 2.1 GiB commit to the 23 columns in
$\mathbb{E}$ of the three witnesses on $|D| = 2^{22}$ points: their
codewords, 2.3 GB, and their Merkle trees.

The rule of improvement allows at most 3 % more time and 1 % more memory,
0.07 GB on the frugal path. So the change went back to step 3, with three
implementation ideas. The first two are implemented (triton-vm `5278ea17`;
tasm-lib `c775ce3e`, `b2b8156e`), the third is open, and section
[Padded Height 2^18](#padded-height-218) adds the rest:

1. **Commit without storing the codewords.** Hash each row as it is
   computed, keep only the upper levels of the trees, and recompute the rows
   and lower subtrees of the opened queries from the polynomials, whose
   degree is less than $2^{17}$. The fixed tuple $\mathsf{P}$ needs its tree
   only at the opened queries.
2. **Close the gap in the proven regime.** Degree bounds of at most $d_y$
   put the witnesses into $\mathsf{RS}[D, d_y]$, with list size $2^{20}$, at
   the cost of the degree correction of the obligations in the verifier.
3. **Lower $\varepsilon_2$ in the conjectured regime** by a second point
   $\zeta'$.

## Implementation

The change includes univariate relativity (I5) and the cheaper verifier of
obligations of section
[A Cheaper Verifier of Obligations](#a-cheaper-verifier-of-obligations).
Its branches start from those of I5; the pull requests of I5 merge first.

| Repository | Branch | Commits |
| :--- | :--- | :--- |
| triton-vm | `autoresearch-plonk-air-evaluation`, on `autoresearch-univariate-relativity` | `61b053b7` `Stark::trace_domain_len`; `741422e0` `air_circuit::AIR_CIRCUIT`; `5278ea17` commitment without stored codewords; `28af6eea` the commitment to $\mathsf{P}$ before proving; `5b11ac1f` the Lookup Argument of the Hash Table; `09c848ed`, `089954f8`, `6dc13c24` the two instructions and the leaf layout; `b295f420` the minimum padded height; `b12862bf` the leaf layout of obligations; `ab716a59` to `2cfecd2c` tests, constants, proof version 12; `1933670a` to `74713535` the specification and its figure of the arguments; `7b6527c6` the test of STIR's search |
| tasm-lib | `autoresearch-plonk-air-evaluation`, on `autoresearch-univariate-relativity` | `b49b8038` to `e57a7be2` the cheaper verifier of obligations; `53976195` to `b2b8156e` `PlonkChecks`, the deferring `StarkVerify`, the circuit, the prover and `plonk.md`; `1ba82fd8` to `6547adfa` the items of section [Padded Height 2^18](#padded-height-218), with the measured prototypes `2e83628e` and `cd4b9400`, which `f43155d0` and `6b6fe5fe` replace; `26e664a7` to `e8f5d106` `plonk.md` at $2^{18}$ and the readers' fixes; `9cd59c71` fingerprints for proof version 12; `01064d66` triton-vm from its branch |
| triton-autoresearch | `autoresearch-plonk-air-evaluation`, on `autoresearch-univariate-relativity` | the features `plonk-air` and `precommit-fixed` of the harness, the crate `air-audit`, this specification, the report and the rows of the tables of the machines |

## Open Items

1. The prover's time and memory for the three trees (section
   [Measured Result](#measured-result)).
2. The proven regime: $\eta = 2/|D|$ is at the boundary of what the chapter
   Obligation Soundness requires (section [Soundness](#soundness)).
3. In the conjectured regime, $\varepsilon_2 = 2^{-132.07}$ exceeds the
   round-by-round error of the proof of $V_2$, $2^{-142.54}$.
4. Obligations on columns in $\mathbb{F}$: $\mathsf{P}$ has nine base-field
   columns, which the obligation format stores as nine elements of
   $\mathbb{E}$, 27 words per row instead of 9.
5. The chapter Zero-Knowledge of triton-vm does not treat obligations, and
   obligations that are not direct get rounds that reveal more points than
   the blinding covers.
6. `StirParams::optimal` chooses the $\eta'_i$ of STIR's analysis in one
   pass; five passes would give 0.64 bits more of conjectured security at
   $N = 2^{28}$ (chapter STIR Soundness). A change of the analysis, not of
   the protocol, outside this idea.
