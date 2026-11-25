# Triton Autoresearch

Rules and records for research on [Triton VM](https://github.com/TritonVM/triton-vm) that an AI agent performs under the direction of a human, the *driver*.
A driver forks the repositories involved, lets the agent produce changes, and proposes them upstream as pull requests.

- [AUTORESEARCH.md](AUTORESEARCH.md): the rules a change must satisfy to be merged, the process, the changelog of merged changes, and the reports of rejected ideas.
- [writing-guide.md](writing-guide.md): rules for the prose of specification chapters and of `specs/`.
- `ideas/`: descriptions of proposed ideas (papers, notes, anything). To propose an idea, put its description here and tell your agent to look at it.
- `specs/`: one specification per idea that a change implements.
- `rejected/`: one report per rejected idea, explaining why, so that it is not tried again without new information.
- [audit-air-soundness.md](audit-air-soundness.md): the AIR audit that the rules require for changes to the AIR.
- `harness/`: the measurement harness (not yet written).

## Getting Started

Clone these four repositories side by side in one directory:

```sh
git clone https://github.com/TritonVM/triton-vm
git clone https://github.com/TritonVM/tasm-lib
git clone https://github.com/Neptune-Crypto/twenty-first
git clone https://github.com/TritonVM/triton-autoresearch
```

Then point your agent at `AUTORESEARCH.md`.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT), at your option.
