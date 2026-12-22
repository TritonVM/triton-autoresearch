# Univariate Batching and the Horner-Step Instructions

## Source

- Note: [triton-vm#259, comment of 2024-08-01](https://github.com/TritonVM/triton-vm/issues/259#issuecomment-2262976105),
  which proposes a set of instructions for the recursive verifier:
  `shift_divine`, `sponge_absorb_inplace`, `xxxhorner`, and
  `bbbhorner{0,3,6}`. Row I14 of the table *Ideas* of `AUTORESEARCH.md`
  records it.
- Implementation: the `triton-vm` branch `univariate_batching`, tip
  "refactor!: Drop `dot_step`, add `horner_step`". It batches with the powers
  of one indeterminate and replaces the dot-step instructions with Horner
  steps. This change keeps the dot-step instructions, for the reason in
  section [Where the Source Did Not Match Triton VM](#where-the-source-did-not-match-triton-vm).

The note is a list of instructions with a cost estimate, not a protocol. This
specification therefore states the protocol change the instructions are for,
and takes from the note only the shape of the Horner-step instruction.

## Notation

This specification uses the notation of the chapter
[Soundness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/soundness.md),
which defines every symbol below.

| Symbol | Meaning |
| :--- | :--- |
| $\mathbb{F}$, $\mathbb{E}$ | The base field and its cubic extension |
| $\mathsf{c}$ | The number of AIR constraints, 620 after this change |
| $\mathsf{n}_\mathsf{main}$, $\mathsf{n}_\mathsf{aux}$ | The number of main and of auxiliary columns, 384 and 94 after this change |
| $k$ | The number of quotient segments, 4; there are $k + 1$ randomized segments |
| $\kappa$ | The indeterminate whose powers weight the AIR constraints, in round 2 |
| $\mu, \nu, \gamma$ | The indeterminates whose powers weight the trace columns, the randomized segments and the four DEEP words, in round 4 |
| $\varepsilon_\mathsf{fw}$ | The probability that mutual correlated agreement fails for one line |
| $\lambda$ | The security level, as section *Soundness* of `AUTORESEARCH.md` defines it |

## The Change

The change has two parts, which do not work apart: batching alone costs more
than it saves, because the verifier must then compute the powers.

### Univariate Batching

In rounds 2 and 4, the verifier samples one indeterminate per batched family
instead of one weight per batched object, and the weight of the $i$-th object
is the $i$-th power of its family's indeterminate.

- **Round 2.** The verifier samples $\kappa \in \mathbb{E}$. AIR constraint
  $j$ has weight $\kappa^j$, for $0 \leqslant j < \mathsf{c}$. The predecessor
  samples $\mathsf{c}$ weights.
- **Round 4.** The verifier samples $\mu, \nu, \gamma \in \mathbb{E}$, in that
  order. Trace column $i$ has weight $\mu^i$, with the main columns first and
  the auxiliary columns after them; randomized segment $i$ has weight $\nu^i$;
  and the DEEP word of the $j$-th of the four points has weight $\gamma^j$.
  The predecessor samples
  $\mathsf{n}_\mathsf{main} + \mathsf{n}_\mathsf{aux} + k + 1 + 4$ weights.

Nothing else about the two rounds changes: the batched values, the order of
the columns, and every later round are as before.

### The Instructions `b_horner3` and `x_horner3`

Two instructions are added, with opcodes 96 and 104. Each performs three steps
of Horner's rule on coefficients it reads from RAM, with three powers of the
indeterminate taken from the stack, and accumulates into an extension field
element on the stack. The chapter
[Instructions](https://github.com/TritonVM/triton-vm/blob/master/specification/src/instructions.md)
of the specification defines them, and the chapter
*Instruction-Specific Transition Constraints* gives their constraints. In
short, with the pointer `st0`, the accumulator `(st1, st2, st3)`, and the
extension field elements `z₁`, `z₂`, `z₃` in `(st4 … st12)`:

- `b_horner3` reads three base field elements from the descending addresses
  `st0`, `st0-1`, `st0-2`, replaces the accumulator `acc` with
  `acc·z₃ + RAM[st0]·z₂ + RAM[st0-1]·z₁ + RAM[st0-2]`, and decreases `st0` by
  three.
- `x_horner3` reads nine base field elements from `st0` down to `st0-8` as
  three extension field elements `c₀`, `c₁`, `c₂`, replaces `acc` with
  `acc·z₃ + c₀·z₂ + c₁·z₁ + c₂`, decreases `st0` by nine, and writes the three
  words of `c₂` into `st13`, `st14`, `st15`. Those three words are its witness
  for the last element it read: the AIR gives each row six helper variables,
  and the instruction reads nine words.

Neither instruction checks that `z₁`, `z₂`, `z₃` are consecutive powers of one
element. It uses them as they are, and the program is responsible for putting
the powers there. The specification of each instruction states this, so a main
table that satisfies the constraints records what the specification describes
whatever is in those registers.

The number of coefficients per step, three, is the constant
`HORNER_NUM_COEFFICIENTS` of `triton-vm:triton-isa/src/instruction.rs`. The
VM and the AIR both derive their word counts from it.

### Recursive Verifier

The tasm verifier changes in three further ways, all of them local to
tasm-lib and none of them visible to the Rust verifier or to the protocol.
They are part of this change because without them the padded height of the
workload does not fall below $2^{19}$, which is where the gain of this change
is.

- **Row hashing without a snippet call.** `VerifyTableRows` absorbs a revealed
  row from memory with `sponge_absorb_mem` instead of calling
  `HashStaticSize`. A row's length is not a multiple of the rate, so a static
  buffer holds the padding of `hash_varlen` from the row's last partial chunk
  on; per row, the last few words are copied into the buffer and the buffer is
  absorbed. The digest is the one `hash_varlen` produces.
- **Unrolled authentication paths.** `VerifyTableRows` dispatches on the
  Merkle tree's height once and then runs one `merkle_step` per level, instead
  of a loop with `recurse_or_return`. The largest height it accepts is 31,
  which covers padded height $2^{28}$ with expansion factor 4.
- **The DEEP loop.** The loop over the queried points replaces its counter
  with `recurse_or_return`; the weight $\gamma^0 = 1$ is not multiplied out;
  the domain offset is negated once before the loop; and $\gamma^2$ and
  $\gamma^3$ are folded into the segment weights, negated, so that each
  segment term needs one inner product and no further multiplication. The
  file `tasm-lib:tasm-lib/src/verifier/agreement.md` states the resulting
  layout of the weights in memory and why it gives the same $y(x)$ as the
  Rust verifier.

The static buffer of the first item is the only new static-memory write.
`tasm-lib`'s test `verify_with_poisoned_memory` fills static memory, the
challenges, and the start of the dynamically allocated pages with random
values before running the verifier, so that a missing initializing write
fails a test.

## Implementation

### triton-vm

- `triton-isa/src/instruction.rs`: the constant `HORNER_NUM_COEFFICIENTS`, the
  two variants `BHorner3` and `XHorner3` with opcodes 96 and 104, their names,
  and their argument counts.
- `triton-isa/src/parser.rs`: the two instruction names.
- `triton-vm/src/vm.rs`: `VMState::horner_step`, which both instructions use,
  and the helper variables each sets.
- `triton-air/src/table/processor.rs`: `instruction_horner_step`, which builds
  the constraints of both instructions from `HORNER_NUM_COEFFICIENTS`. The
  order in which it returns its constraint groups is deliberate: the
  accumulator constraints come last and the RAM constraint second, which is
  where the build's degree-lowering columns are cheapest.
- `triton-vm/src/stark.rs`: `powers_of`, the sampling of $\kappa$ in prover
  and verifier, and `LinearCombinationWeights::sample`, which now samples
  three scalars and expands their powers.
- `triton-vm/src/table/processor.rs`: the factor that the two instructions
  contribute to the Ram Table's running product.
- `triton-vm/src/proof.rs`: `CURRENT_VERSION` from 9 to 10. The change alters
  both the ISA and the proof system.
- `triton-vm/src/stark/soundness_doc.rs`: the parameters `num_constraints` and
  `deep_curve_degrees`, the two error terms that use them, and the three new
  constants the chapter states.
- `specification/src/`: the chapters named in section
  [The Change](#the-change), and the chapter Soundness as section
  [Soundness](#soundness) describes.

### tasm-lib

- `tasm-lib/src/array/horner_rows.rs`: `HornerOfXfes`, which batches a list of
  extension field elements, `HornerOfTwoRows`, which batches a main row and an
  auxiliary row together, and the helpers `write_powers`,
  `write_powers_times_top` and `write_alpha_powers`, which write the powers a
  snippet needs into memory.
- `tasm-lib/src/verifier/stark_verify.rs`: the two sampling steps, the
  preparation of the weights, and the DEEP loop.
- `tasm-lib/src/verifier/master_table/verify_table_rows.rs`: the row hashing
  and the unrolled authentication paths.
- `tasm-lib/src/library.rs`: `num_allocated_words`, which the poisoned-memory
  test uses.

## Soundness

The chapter Soundness bounds the knowledge error of the IOP after this change.
Rounds 2 and 4 are rewritten; no other round changes.

- **Round 2** derives its factor. The weights are the powers of $\kappa$, so
  the condition that the batched quotient is a polynomial is that a univariate
  polynomial of degree at most $\mathsf{c} - 1$, whose coefficients are a
  nonzero row of the matrix $M$ of that section, vanishes at $\kappa$. It has
  at most $\mathsf{c} - 1$ roots, so
  $\varepsilon_\kappa = \ell(\mathsf{c} - 1)/\vert \mathbb{E} \vert$, against
  $\ell/\vert \mathbb{E} \vert$ for the predecessor. The derivation uses no
  result on Reed-Solomon codes.
- **Round 4** assumes its factor. Each of the three batched families is a
  parametrized curve instead of an affine family, of degree
  $\mathsf{n}_\mathsf{main} + \mathsf{n}_\mathsf{aux} - 1$ in $\mu$, $k$ in
  $\nu$, and 3 in $\gamma$. The results the chapter cites for affine families
  do not cover curves: a bound on an affine family says that few of its
  coefficient vectors are bad, and a curve is a set of
  $\vert \mathbb{E} \vert$ of those vectors.
  [BCIKS20, Theorem 1.5](https://eprint.iacr.org/2020/654) does prove
  correlated agreement for a curve of degree $d_\mathsf{c}$, with failure
  probability $d_\mathsf{c}$ times the one it proves for a line, but for plain
  rather than mutual correlated agreement, for words rather than tuples, and
  relative to its own line bound rather than the smaller one of
  Dao–Kominers–Thaler that the chapter uses. The chapter therefore still
  states an assumption, in the section *Proven Regime* and again among the
  bullets of *Conjectured Regime*: for a curve of degree $d_\mathsf{c}$,
  mutual correlated agreement fails with probability at most
  $d_\mathsf{c} \varepsilon_\mathsf{fw}$. Under it,
  $\varepsilon_{\mu\nu\gamma} = 484 \, \varepsilon_\mathsf{fw}$, against
  $2 \, \varepsilon_\mathsf{fw}$ for the predecessor. The predecessor's
  analysis needs two applications of mutual correlated agreement, because it
  puts the trace columns and the segments into one affine family; this change
  needs three, because a curve in $\mu$ and a curve in $\nu$ are two curves.

The hypotheses (AIR1) and (AIR2) of `AUTORESEARCH.md` are proven for both new
instructions in the chapter *Instruction-Specific Transition Constraints*,
next to their constraints, in the sections *Soundness of the Horner step*. The
change adds no accumulator column; both instructions contribute a factor to
the Ram Table's running product, and the proofs show that factor is determined
by the two rows and the challenges. `b_horner3` leaves the helper variables
`hv3`, `hv4` and `hv5` free; they are don't-care cells, as the predecessor's
`xb_dot_step` leaves `hv4` and `hv5`. No other free cell is added.

### The Security Level

With STIR, the default low-degree test, at $N = 2^{28}$:

| | Predecessor | This change |
| :--- | ---: | ---: |
| $\lambda$, proven | 81.54 | 81.54 |
| $\lambda$, conjectured | 136.93 | 135.50 |

At $N = 2^{21}$ the conjectured value falls from 142.74 to 140.04. The proven
value is unchanged at both trace lengths, because the query term binds there
and both batching terms are far below it.

The whole loss is round 4. Round 2's factor of $\mathsf{c} - 1$ moves
$\varepsilon_\kappa$ from $-175.4$ to $-167.2$, which is 30 bits below the
binding term and changes $\lambda$ in neither regime at either trace length.
No arrangement of power weights avoids the loss in round 4: the predecessor's
factor 2 is one application of mutual correlated agreement per family, and
every curve of positive degree costs more. Blocking the trace columns, with
one sampled weight per block of $b$ and the powers of one indeterminate within
a block, gives a curve of degree $b - 1$; at $b = 8$ the conjectured value at
$N = 2^{28}$ is 136.29, still below the predecessor's, and the saving over
independently sampled weights is small, since the block weights must still be
sampled and applied.

The change therefore uses allowance A5 of `AUTORESEARCH.md`, which permits a
loss of at most 1.5 bits of the conjectured security level at $N = 2^{28}$,
and no loss of the proven one.

## Completeness

The completeness error does not change, and the chapter
[Completeness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/completeness.md)
needs no new source. Its five sources are the vanishing of a lookup
denominator, a challenge in the trace domain, a DEEP denominator, the
zero-knowledge conflict, and an out-of-domain point of STIR in a later domain.
None of them involves a batching weight. The honest prover produces a proof
that the verifier accepts for every value of $\kappa, \mu, \nu, \gamma$,
including zero: the batched values are then degenerate but both verifiers
compute the same ones.

## Zero-Knowledge

The chapter
[Zero-Knowledge](https://github.com/TritonVM/triton-vm/blob/master/specification/src/zero-knowledge.md)
requires that the weight of the batch randomizer is nonzero and that the
combination is a codeword. The batch randomizer is the auxiliary column of
index $\mathsf{w}$, so its weight is $\mu^\mathsf{w}$, which vanishes exactly
if $\mu = 0$. The probability is $1/\vert \mathbb{E} \vert$, as before, and
the chapter already folds it into the soundness error. The argument of that
chapter uses nothing else about the weights, and the chapter now says so.

The constants of the chapter, $h$, $t$, $k$, $e$ and $f$, do not change.

## Verification

The seven steps of section *Soundness* of `AUTORESEARCH.md` were carried out
as follows.

1. The test `soundness_chapter_agrees_with_code` passes. It gained three
   constants, `num_main_columns`, `num_aux_columns` and
   `num_deep_codeword_components`, which the new error terms need.
2. `cargo test --workspace` passes in both repositories: 575 tests in
   triton-vm, 798 in tasm-lib, with `clippy -D warnings` and
   `cargo fmt --check` clean in both.
3. An agent that did not write the change audited the AIR with
   `audit-air-soundness.md` and found no unconstrained prover freedom, which
   it confirmed by perturbing one processor cell at a time against the
   un-lowered transition constraints. It found four defects in the proofs,
   all repaired: the claim that only the current instruction's constraints
   read a helper variable of its row is false, and the don't-care argument
   needs the per-row `ci` selectors instead; `b_horner3` can be the
   instruction of row 0; and neither proof cited the groups `step_1` and
   `no_io`. It also found that nothing checked the accumulator's value, so
   both instructions now have a `transition_constraints_for_instruction_*`
   test, as every other non-trivial instruction does.
4. The test `test_verify_and_report_basic_features` compares the sponge state
   at the end of the tasm verifier's transcript with the Rust verifier's,
   through `verify_sponge_equivalence`. The negative tests of both verifiers
   pass: `fail_on_too_big_log2_padded_height` and
   `fail_on_too_small_log2_padded_height` on the tasm side, together with
   `verify_bad_auth_path_crashes_vm` and `verify_bad_row_list_length`.
5. A cold reader of the chapters found that
   [BCIKS20, Theorem 1.5](https://eprint.iacr.org/2020/654) proves the curve
   case, which the chapter had said no result covers; the section *Soundness*
   above states what the theorem leaves open. It also found two of the
   predecessor's numbers wrong, both corrected against the chapter's own
   optimizer: replacing $\theta^3$ by $\theta^5$ costs 0.03 and 0.01 bits,
   not 4.2 and 4.5, and the optimal $\eta$ at $N = 2^{21}$ is $2^{-20.84}$,
   not $2^{-23}$.
6. A code reader compared the map of section *Verifier Checks* with
   `Verifier::verify` in full and found no check that the chapter assumes but
   the code lacks, and no error return that the map lacks; all 16 variants of
   `VerificationError` appear in it. Four inaccuracies in its prose were
   repaired. The change adds and removes no error return: neither
   `powers_of` nor `sample_scalars` is fallible.
7. Every constant of the chapter *Zero-Knowledge* has the value the code
   uses: $e = 3$, $f = 2$, $k = 4$, $h = t + kef + 1$, and the STIR folding
   factor $\mathsf{k} = 8$. None of them depends on how the weights are
   sampled.

## Where the Source Did Not Match Triton VM

- **The instruction set.** The note proposes `shift_divine`,
  `sponge_absorb_inplace`, `xxxhorner` and `bbbhorner{0,3,6}`. This change
  adds two instructions, `b_horner3` and `x_horner3`, and no others. The
  variants with other coefficient counts, and the two instructions for
  nondeterminism and hashing, do not reduce the workload's padded height
  further; `x_horner3` reads three extension field elements, where the note's
  `xxxhorner` reads one.
- **No instruction is deleted.** The note's set replaces the dot-step
  instructions. `xb_dot_step` is also used outside the recursive verifier, by
  tasm-lib's ML-DSA verification, so it stays, and `xx_dot_step` stays with
  it. Allowance A1 of `AUTORESEARCH.md`, which permits deleting an
  instruction, is therefore not used.
- **The cost estimate.** The note states "37 cycles per 100 X". That figure
  covers 30 extension field elements, 90 words, not 100. This specification
  takes no cost estimate from the note; section
  [Expected Effect on the Metrics](#expected-effect-on-the-metrics) gives
  measured numbers instead.
- **No precomputed powers.** The note's instructions take the indeterminate
  from the stack. This change keeps that: the three powers sit in `st4` to
  `st12`, and no instruction computes a power of the indeterminate from a
  lower one. A program that batches a long list computes $\alpha^2$ and
  $\alpha^3$ once, with `xx_mul`.

## Expected Effect on the Metrics

Compared with the predecessor. The metrics, their symbols and the workload,
two-to-one recursive verification of padded height $2^{20}$, are those of
section *Metrics* of `AUTORESEARCH.md`. The numbers below come from a
measurement of the prototype on the machine `avorai-k48`, taken while the
machine was not idle, and with the harness's own lock file modified, so the
harness gave no verdict. The measurement of section *Measurement Procedure*
of `AUTORESEARCH.md` replaces them.

- **The padded height halves**, from $2^{20}$ to $2^{19}$, because the
  maximal row count $H$ falls from 637,396 to 515,195, below $2^{19}$. The
  bound is the height of the OpStack table. Every other gain follows from
  this one.
- **The prover times fall** by about 54 %, from 70.38 to 32.09 seconds with
  the caching prover and from 67.63 to 32.88 seconds with the frugal one.
- **The peak memory falls** by about 48 %, from 55.22 to 28.43 GB with the
  caching prover and from 13.54 to 7.02 GB with the frugal one.
- **The proof size falls** slightly, from 764,744 to 760,168 bytes. The
  smaller padded height shortens the authentication paths; the number of
  queries does not change.
- **The column counts and the constraint count rise**, from 380 main and 91
  auxiliary columns to 384 and 94, and the constraint count from 613 to 620.
  The chapter *Arithmetization Overview* of the specification, which the test
  `update_arithmetization_overview` regenerates, gives both. The Horner
  constraints are of high degree, so the build adds degree-lowering columns
  for them. Against the halved padded height this costs little, but it is why
  the prover times do not fall by the full factor two.
