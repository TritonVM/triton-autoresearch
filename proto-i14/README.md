# I14 prototype: exploration tools and logs

- `aircount/`, `aircount-pred/`: count the degree-lowering columns and constraints of the AIR of the prototype and of the predecessor. Their path dependencies assume the layout `stir-worktrees/{proto/triton-autoresearch, proto/triton-vm, triton-vm}`, with `stir-worktrees/triton-vm` on the predecessor. `I14_SET` and `I14_DIAG` select prototype variants.
- `cost_model*.py`: cost models for instruction-set variants, calibrated on the I16 profile.
- `profiles/`: VM and prover profiles of the harness runs, numbered as in the measurements table.
- `shelf/`: the shelved fused fold instruction `x_fold_step` (patches, profiles, timings).
- `logs/`: harness logs of the prototype runs; the table rows are in `../measurements/avorai-k48.md`.

The prototype commits are on the branches `autoresearch-i14-proto` of triton-vm and tasm-lib. Run 9 in the measurements table (triton-vm 808092b6, tasm-lib 7f921708) is the current state.
