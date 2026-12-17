# Fixes for Four Reported Defects of the AIR

## Source

Four reports on Triton VM v9.1.0 (`triton-vm` commit `2eb529e6`), in the
directory `ideas/audit-reports/`. Three of the defects were reported by
GitHub user tcp-raw; the fourth was found by an internal audit of the VM's
failure conditions against the AIR.

| Defect | Report | Kind | Reported by |
| :--- | :--- | :--- | :--- |
| D1 | `01-recurse-on-empty-jump-stack.md` | soundness | tcp-raw |
| D2 | `02-call-into-argument-word.md` | soundness and completeness | internal audit |
| D3 | `03-merkle-step-as-first-instruction.md` | completeness | tcp-raw |
| D4 | `report-program-table-hash-input-padding.md` | soundness | tcp-raw, by email on 2026-12-02 |

Every commit that fixes a defect reported by tcp-raw credits them as the
commits of `twenty-first` pull request #286 do: the message body says
"Reported in an audit report by tcp-raw.", and the trailers are
`Reported-by:` and `Co-authored-by:` with tcp-raw's GitHub no-reply address.
The chapters of the specification that the fixes change name tcp-raw as well.

## The Defects

A *soundness defect* lets a prover produce a proof that the verifier accepts
for a claim that the VM contradicts. A *completeness defect* makes the honest
prover fail for a claim that the VM confirms.

- **D1.** On an empty jump stack, the VM crashes on `recurse`, and on
  `recurse_or_return` in both of its branches. The AIR had no constraint for
  this case. In the AIR, `recurse`, and the recursing branch of
  `recurse_or_return`, set `ip` to `jsd`, which is 0 on an empty jump stack.
  A prover could thus prove a run in which the program restarts at address 0
  instead of crashing.
- **D2.** A `call` may jump to the address of another instruction's argument.
  There, the VM executed the instruction that the argument belongs to,
  while the AIR decodes the argument as an opcode and the next word as its
  argument. One digest had two meanings: a prover could prove executions that
  the VM does not perform, and the honest prover could not prove some
  executions that the VM does perform.
- **D3.** The initial constraint on `RunningEvaluationHashInput` absorbed the
  first row's input only if the first instruction is `hash`. The prover fills
  the column for `merkle_step` and `merkle_step_mem` too, so no program
  beginning with either could be proven.
- **D4.** In the Program Table, `IsHashInputPadding` and `IsTablePadding` could
  both change from 0 to 1 in the same row, at a multiple of 10. The rows with
  `IsHashInputPadding` 0 could then hold a padded program
  $P \Vert 1 \Vert 0^j$, which the Hash Table hashed like $P$. The processor
  could execute its padding words, `push 0` followed by `halt`, so an
  execution that fails by running past the end of $P$ could be proven to halt.

Each defect is a noticeable disagreement in the sense of allowance A4 of
`AUTORESEARCH.md`: it occurs with probability 1. For the soundness defects of
D1, D2 and D4, the trace of the false claim satisfies every constraint, so the
verifier accepts its proof whatever its challenges. For the completeness
defects of D2 and D3, the constraints contradict the honest trace, so the
honest prover fails on every such claim. Both probabilities exceed the
predecessor's errors, $2^{-81.54}$ for soundness in the proven regime and
$\varepsilon_\mathsf{C} = 2^{-155.4}$ for completeness.

## The Change

All changes are in `triton-vm`. `tasm-lib` changes only because its
`StarkVerify` evaluates the AIR's constraints with code that `triton-vm`
generates, and because its test fingerprints and snapshots depend on the AIR.

- **D1.** Instruction `recurse` gets the constraint `jsp·hv0 - 1`, and
  instruction `recurse_or_return` the constraint `jsp·hv1 - 1`, which applies
  in both branches. The VM sets `hv0` for `recurse`, and `hv1` for
  `recurse_or_return`, to the inverse of the length of the jump stack, or to 0
  if the jump stack is empty. `hv0` of `recurse_or_return` keeps its meaning.
- **D2.** The VM decodes the instruction at `ip` from the program's words, as
  the AIR does. Word `ip` is the opcode. If the instruction takes an argument,
  word `ip + 1` is the argument, or 1 if `ip + 1` is past the end of the
  program. An invalid opcode or argument crashes the VM. `VMState` holds the
  program's words in a new private field, computed once in `VMState::new`.
  The AIR does not change.
- **D3.** The initial constraint on `RunningEvaluationHashInput` absorbs the
  first row's input for `hash`, `merkle_step` and `merkle_step_mem`:

  ```text
    (ci - 18)·(ci - 36)·(ci - 44)·(RunningEvaluationHashInput - e₀)
  + hash_deselector·(RunningEvaluationHashInput - 🚪·e₀)
  + merkle_step_deselector₆·(RunningEvaluationHashInput - 🚪·e₀ - Σ_{j<5} 🧄_{5+j}·hv_j)
  ```

  Here $e_0$ is the default initial value of an evaluation argument, and 18,
  36 and 44 are the opcodes of `hash`, `merkle_step` and `merkle_step_mem`.
  `merkle_step_deselector₆` is the product of the six factors of the usual
  deselector that do not involve `ib3`; it is 1 for `merkle_step` and
  `merkle_step_mem` and 0 for every other opcode.
- **D4.** The Program Table gets the transition constraint
  `(1 - IsHashInputPadding)·IsTablePadding'`: table padding begins only after
  a row of hash-input padding.

Each fix has a regression test in `triton-vm`:

| Defect | Test |
| :--- | :--- |
| D1 | `recurse_on_empty_jump_stack_violates_transition_constraints`, `recurse_or_return_on_empty_jump_stack_violates_transition_constraints` |
| D2 | `call_into_argument_executes_argument_as_instruction`, `call_into_argument_takes_next_word_as_argument`, `argument_past_end_of_program_is_1` |
| D3 | `program_beginning_with_merkle_step_can_be_proven`, `program_beginning_with_merkle_step_mem_can_be_proven` |
| D4 | `table_padding_cannot_begin_together_with_hash_input_padding` |

## Soundness

The proofs of (AIR1) and (AIR2) of `AUTORESEARCH.md`, section *Proving
Soundness*, are in the chapters of the specification next to the constraints
they concern:

- D1: chapter *Instruction-Specific Transition Constraints*, sections
  *Soundness of the jump stack check* of `recurse` and of
  `recurse_or_return`. The changes add no accumulator. The new constraints
  determine `hv0` of `recurse` and `hv1` of `recurse_or_return`, which were
  free before, so they remove free cells and add none.
- D3: chapter *Processor Table*, section *The First Row of
  `RunningEvaluationHashInput`*. It proves (AIR1) for the accumulator in the
  first row, and that the absorbed value is the input that the instruction
  sends to the Hash Table.
- D4: chapter *Program Table*, section *Soundness of the Padding Indicators*.
  It proves that the Processor Table looks up exactly the program's words,
  and that the Hash Table receives exactly the program padded as Tip5 pads
  variable-length input.
- D2 does not change the AIR. Chapter *Data Structures*, section *Program
  Memory*, now states how the VM decodes instructions, and that the Program
  Table and the Processor Table decode them in the same way.

The Processor Table combines the constraints of all instructions into a fixed
number of constraints, so the constraints of D1 add none to the count. The
constraint of D4, and the constraint that defines the degree-lowering column
of D3, raise the constant `num_constraints` of the chapter Soundness from 611
to 613. The values of $\lambda$ that the chapter computes do not change at
the precision it prints them: 81.54 in the proven regime and 136.93 in the
conjectured regime at $N = 2^{28}$.

The completeness error does not change. The new helper variables are inverses
of `jsp`, which does not depend on a challenge.

## Where the Reports Did Not Match the Change

- **D2.** The report recommends the change of the VM, and offers as an
  alternative a change of the AIR that forbids executing an argument. The
  change follows the recommendation: it leaves the AIR and the proof format
  unchanged, and every proof that the verifier accepts keeps its meaning. It
  does not implement the report's further suggestion, that `Program::decode`
  and the disassembler report `call`s into arguments.
- **D3.** The report suggests computing the input with the same function as
  the transition constraint. That function reads `st0` through `st9` and
  multiplies `hv0` through `hv4` with `hv5`. Two problems follow. First, the
  leaves `st0` through `st9` are themselves initial constraints, and the
  constraint builder copies every constraint's root node, so the generated
  code would contain two nodes with one identifier. Second, the products with
  `hv5` raise the degree to 9, and degree lowering then adds auxiliary
  columns, which the code generator does not support for initial
  constraints. The change instead substitutes the values that the first row
  must have, $\mathtt{st}_j = 0$ and $\mathtt{hv5} = 0$. The chapter proves
  $\mathtt{hv5} = 0$ from the U32 Table's range check of `st5'`, as the
  report suggests. With the deselectors of `merkle_step` and
  `merkle_step_mem` merged into one of degree 6, the constraint costs one
  degree-lowering column; with two deselectors of degree 7, it cost three.
- **D4.** The change uses the constraint that the report proposes.

## Immutable Parameters

D1, D3 and D4 change only the AIR. D2 changes how the VM executes a program
that jumps to the address of an argument. For such a program, the predecessor's
VM and AIR disagree: the VM's result was either a crash or a result that the
honest prover could not prove, unless the two decodings happened to agree. The
changed VM produces the result that the predecessor's verifier already
accepted. A program that runs on the predecessor's VM can therefore end
differently on the changed VM, which section *Immutable Parameters* of
`AUTORESEARCH.md` forbids. Allowance A4 permits it for this case. The digests
of all programs are unchanged.

## Expected Effect on the Metrics

Compared with the predecessor, the change of idea I2. The changes cost
performance and gain none, so allowance A4 covers them.

- **The prover times and the peak memory** grow by about one main column in
  380, 0.3 %, which is inside the noise margins.
- **The proof size** grows by one base-field element per opened main row.
- **The maximal row count** may grow: `StarkVerify` reads one more main
  column per opened row and evaluates 2 more constraints.
