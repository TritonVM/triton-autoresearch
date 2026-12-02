# Triton Autoresearch

Rules and records for research on [Triton VM](https://github.com/TritonVM/triton-vm) that an AI agent performs under the direction of a human, the *driver*.
A driver forks the repositories involved, lets the agent produce changes, and proposes them upstream as pull requests.

- [AUTORESEARCH.md](AUTORESEARCH.md): the rules a change must satisfy to be merged, the process, the changelog of merged changes, and the reports of rejected ideas.
- [writing-guide.md](writing-guide.md): rules for the prose of specification chapters and of `specs/`.
- `ideas/`: descriptions of proposed ideas (papers, notes, anything). To propose an idea, put its description here and tell your agent to look at it.
- `specs/`: one specification per idea that a change implements.
- `rejected/`: one report per rejected idea, explaining why, so that it is not tried again without new information.
- [audit-air-soundness.md](audit-air-soundness.md): the AIR audit that the rules require for changes to the AIR.
- [harness/](harness/README.md): the measurement harness.
- [transaction/](transaction/src/main.rs): an optional benchmark, the time and peak memory of proving a four-in, four-out `ProofCollection` transaction of [neptune-core](https://github.com/Neptune-Crypto/neptune-core), which it needs cloned beside the other repositories. It is informational only: no rule reads it, and it does not decide whether a change improves performance, which section [Performance](AUTORESEARCH.md#2-performance) alone decides.
- `measurements/`: one table of measurements per machine, which the harness appends to.
- `profiles/`: the profiles that the harness writes with each measurement. Git ignores this directory.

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

## Contributing

Contributions are invited. Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

By submitting a contribution, you confirm that you have the right to license it on these terms. If an AI agent produced the contribution, the human who directed the agent is the contributor: they make this grant and take responsibility for the content. Do not copy third-party material, including text from the sources in `ideas/`, into tracked files unless its license permits redistribution under the terms above.
