# Report: Interpolant Hints for the STIR Leaves, Not Concluded

This report records a change to the recursive verifier that was implemented
and verified, but not measured to a verdict. It states the conclusion and
where the work is. It proposes no change to any repository.

## The Change

`StirVerify`, the STIR verifier in Triton assembly, reads proof hints in
place of the quotient values of the revealed leaves of every round after the
first. In the predecessor, the hints of a leaf with k points are the k
quotient values. In the change, they are the k coefficients of the polynomial
of degree less than k that takes these values at the leaf's points.

With the coefficients, the verifier computes the degree-corrected fold of a
leaf and the leaf's part of the check at the random point γ in closed form:
five dot products of k elements per leaf, with the instruction
`xx_dot_step`, instead of 2k inversion steps. The coefficients and the values
determine each other, because the k points of a leaf are distinct, so the
check at γ binds the hints as before.

## Conclusion

The change is not proposed for merging, because the measurements do not
settle whether it improves performance. The rest of this section gives what
is known.

**Row counts.** On the two-to-one workload (V₂, two verifications), measured
with the harness at triton-autoresearch commit 4f507e18:

| Table | Predecessor | Candidate | Change |
| :--- | ---: | ---: | ---: |
| Processor | 506,654 | 467,184 | −39,470 |
| OpStack | 518,183 | 467,227 | −50,956 |
| Ram | 397,742 | 447,290 | +49,548 |
| Hash | 277,286 | 277,568 | +282 |
| Program | 127,900 | 128,370 | +470 |
| Maximal row count H | 518,183 | 467,227 | −9.8 % |

The padded height stays 2¹⁹. The Ram table grows because each `xx_dot_step`
reads 6 words: a leaf reads its coefficients and a table of powers once per
dot product, where the predecessor read each quotient value twice.

**Soundness.** The tasm verifier divides by three new quantities: the
degree-correction challenge ψ, the folding challenge z and 1 − ψz. An
honest proof therefore makes it crash with additional probability
3/|F_ext| per round. The agreement argument in
`tasm-lib/src/verifier/agreement.md` covers the change; five rounds of cold
readers and two rounds of code readers found no remaining defect.

**Time and memory.** Not measured to a verdict. The measurements on the
machine `avorai-k48`, in the order taken:

| Run | tasm-lib | Time, caching (s) | Memory, caching (GB) | Time, frugal (s) | Memory, frugal (GB) | Proof size (bytes) |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: |
| 1 | 4ebb4e27 (predecessor) | 31.57 | 28.41 | 33.84 | 7.01 | 757,408 |
| 2 | 7ca333c7 (candidate) | 31.92 | 28.38 | 33.58 | 7.10 | 757,168 |
| 3 | 4ebb4e27 (predecessor) | 31.86 | 28.40 | 35.84 | 7.02 | 757,408 |
| 4 | 4ebb4e27 (predecessor) | 31.34 | 28.40 | 33.60 | 7.02 | 757,408 |

Runs 1 to 3 do not count: other jobs loaded the machine, so the predecessor's
frugal time differs by 5.9 % between runs 1 and 3, above the noise margin of
3 %. They were also taken from working trees with uncommitted files. Run 4 is
clean; the clean run of the candidate after it was interrupted. In run 2, the
candidate's frugal memory is 1.2 % above the mean of runs 1 and 3, above the
noise margin of 1 %; whether this repeats is open.

**Proof size.** The candidate's proof is 240 bytes smaller: 6 digests fewer
in the authentication structures. The change alters the program of V₂, so
the Fiat–Shamir transcript samples other indices, whose authentication paths
happen to share more digests. This difference does not come from the change
itself.

**Open questions.** Whether the change degrades frugal memory. Whether the
lower H is worth a larger Ram table, since lowering the padded height of V₂
to 2¹⁸ requires both tables to shrink.

## Where to Look

- tasm-lib, branch `stir-leaf-interpolant-hints`, commit 7ca333c7, one commit
  on `autoresearch-i14` (4ebb4e27). It builds against triton-vm's branch
  `autoresearch-i14` (2792b852) and needs `RUST_MIN_STACK=67108864` to
  compile.
- In that commit: `tasm-lib/src/verifier/stir.rs`, functions
  `ProofHints::new` (the hints), and the labels `quotiented_leaves`, `tables`
  and `quotiented_leaf_loop` (the closed forms, with their derivation in a
  comment); `tasm-lib/src/verifier/agreement.md`, the stream of the proof
  hints and the folds of later rounds (the proof), and item 5 of its open
  items (the completeness error).
