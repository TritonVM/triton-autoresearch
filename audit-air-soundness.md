# Audit AIR soundness

Find places where the constraints fail to pin a value a malicious prover controls.
Soundness is a **∀-over-all-constraint-satisfying-assignments** property. The honest
trace is irrelevant. If you ever find yourself writing "on this row, column X = …"
because that's how the prover *fills* it, stop — ask what *forces* it.

## The one rule that prevents most misses

> **Reason as the adversary, never as the honest trace generator.**
> For every variable that appears in a guard, first write down *which constraint
> confines its value, and to what finite set*. Treat everything not so confined as
> adversarially chosen. A guard variable whose domain is not pinned by a **cited**
> constraint is itself a finding.

The classic failure (and why "sound" verdicts are usually false): plugging the
*expected/honest* values into a constraint and seeing 0. That proves completeness,
not soundness.

## Core method: symbolic pinning

Running-argument / accumulator constraints (log-derivatives, permutation products,
evaluation arguments) are **linear in their target column** `X'`. Write:

```
C(X') = coeff · (X' − X) + const
```

`X'` is **pinned ⇔ coeff ≠ 0**. So the audit question is never "plug in values":

> **Can the adversary make `coeff = 0` while satisfying every *other* constraint?**

Procedure per accumulator column:
1. Locate its transition constraint (and any helper that builds it).
2. Expand it as the guarded sum it is: `Σ guardᵢ · relationᵢ`.
3. Collect the coefficient of `X'` symbolically: `coeff = Σ (guards that multiply an X'-bearing relation)`.
4. For each variable in `coeff`, cite the constraint(s) confining it and its legal set.
5. Search that domain for an assignment giving `coeff = 0`. Include **adversarial
   field values** (e.g. a pointer delta of `−2`, not just `0`/`1`), not just the
   honest ones. If such an assignment exists and satisfies the other constraints →
   **unpinned** (exploitable: the freedom flows into the terminal / cross-table arg).

Worked example (a real Triton VM RAM bug, fixed in `triton-vm` commit `3ab3b73a`): `coeff = ram_pointer_difference + it·(it−1)`.
On a padding row `it = PADDING_INDICATOR = 2`, so `coeff = ram_pointer_difference + 2`. Nothing
confines `ram_pointer_difference` (RAM pointers jump arbitrarily by design), so the
adversary sets it to `−2` → `coeff = 0` → column free. The honest prover uses `0`
(coeff = 2, pinned), which is why honest-config reasoning misses it.

Known fixes in `triton-vm`, for validating a method or a test against a real bug:

- `3ab3b73a`: pin the clock-jump-difference log-derivative on RAM padding rows (the worked example).
- `84b3a3aa`: confine the RAM column `InstructionType` to its legal set.
- `b6420ebc`: make the Hash Table and Program Table AIR sound.

## Missing-constraint checklist — sweep ALL columns/tables, not just the suspicious-looking one

"Look for bugs" breeds confirmation bias toward the last shape you saw. Run this
fixed taxonomy across every table and every column:

1. **Accumulator unpinned on padding / boundary rows.** Every aux running
   sum/product/log-derivative: prove `coeff ≠ 0` on into-padding, padding→padding,
   and the first row — with adversarial guard variables.
2. **Range / domain not enforced.** Every selector / type / mode / counter column:
   is it forced into its legal finite set on **every** row (initial + transition
   closure)? Hunt transitions where increment/wrap/reset constraints are
   *simultaneously vacuous* (e.g. a counter reset that's disabled in some row).
3. **Deselector partition completeness.** Wherever constraints combine as
   `Σ deselectorᵢ · caseᵢ`, prove `Σ deselectorᵢ ≡ 1` over the reachable domain. If
   they don't sum to a unit, some reachable row enforces nothing.
4. **Inverse / indicator witness columns.** Any `x · x⁻¹` or witness-defined boolean
   (e.g. `iord`, `*Inv`): can the adversary pick the witness to flip a derived
   selector? Prove the witness is forced to the true value.
5. **Initial / terminal anchoring with no free rows between.** Every accumulator must
   be anchored at row 0 (initial constraint), consumed at the terminal/cross-table,
   and pinned on every row between. A column lacking an initial constraint is free at
   row 0; a column unpinned anywhere before its terminal is exploitable.
6. **Direction & correctness.** "An update happens" vs "the update is *correct*";
   one-directional relations (`only-if` without `if`); cross-table values assumed
   equal but not independently pinned on both sides.

## Robust vs fragile guards (quick triage)

- **Robust** (rarely buggy): bit-complement guards (`b` / `1−b` on a constrained
  bit), and raw-value guards whose zero-sets meet only at the single update point.
- **Fragile** (audit hard): deselectors keyed to active-execution values (they
  vanish on padding/idle rows), and raw differences the adversary controls. Flag
  every fragile-guarded accumulator for full coefficient analysis.

## Mechanize it (preferred deliverable)

Human/LLM reasoning keeps defaulting to the honest config; a test does not. Where the
framework exposes constraints programmatically (Triton VM: `ConstraintCircuitBuilder`,
`AIR::transition_constraints`, `circuit.consume().evaluate(main, aux, challenges)`,
`NUM_MAIN_COLUMNS`/`NUM_AUX_COLUMNS`, `master_main_index`/`master_aux_index`):

- Write a property test that, for every aux column × table, builds the transition
  constraint, varies only that column across a window, and asserts some constraint
  rejects the change — at adversarial guard-variable assignments (small ints **plus**
  field values like `−2`/large), on padding and boundary transitions.
- Write a companion test asserting every selector/counter column is confined to its
  legal set on every reachable transition.
- **Validate the test catches bugs**: temporarily revert one of the known fixes listed above and confirm
  the test fails; restore. A test that only ever passes proves nothing.

These tests live in this repository, as a crate that depends on the local `triton-vm`
checkout by path. They are instructions for the auditing agent, not part of
`triton-vm`, so they are never added there.

## Reporting discipline

Retire the word **"sound."** It means "I didn't find a bug," but it reads as "there
is no bug." Report the **discharged obligation and the residual assumptions**:

> "Pinned under adversarial coefficient analysis, *assuming* `InstructionType ∈ {0,1,2}`
> (enforced by constraint X at file:line). **Not verified:** …"

Calibrate confidence to method strength. If a guard variable's domain is unproven,
the verdict is **unverified**, not sound. Prefer constructing a concrete
constraint-satisfying counterexample over asserting safety.

## Process

1. Inventory every aux (accumulator) and selector/counter column per table.
2. Triage guards (robust vs fragile).
3. For each column, run the symbolic-pinning method + the relevant checklist classes.
4. For each candidate gap, **construct** the adversarial assignment and confirm it
   satisfies the other constraints (write a probe test in this repository if the framework allows).
5. Validate the method on one of the known fixes listed above (separately), then sweep **blind** —
   do not stop after re-finding known bugs.
6. End with a completeness critic: which columns were verified symbolically vs.
   eyeballed? which guard domains remain unproven? Report those as open.
