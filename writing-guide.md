# Writing Guide

Rules for writing and editing technical chapters of the specification of Triton VM, in `triton-vm:specification/src/`, and the specifications in `specs/`. They apply to human authors and to agents alike. Examples are taken from the chapter on [soundness](https://github.com/TritonVM/triton-vm/blob/master/specification/src/soundness.md).

## Process

**Write, re-read, revise, in a tight loop.** Quality writing comes from repeating this loop many times over small pieces of text, not from one draft followed by one review.

**Re-read as a weaker reader.** When reading your own text, take the position of a reader who is less clever and less knowledgeable than you, is easily confused, and does not share your context. Ask where that reader stumbles and what questions they would raise. Then revise the text so that it pre-empts those stumbles and questions.

**For agents: use a cold reader.** An agent re-reading its own text still has the whole conversation in context, so it cannot fully forget what it knows. Give the passage, and nothing else, to a fresh agent with no context. Ask it to list where it stumbles and what it would ask. Revise, then repeat with another fresh agent, because the first one has now seen the earlier draft.

**Check each passage's place and purpose.** When revising a sentence, paragraph or section, state in one sentence what it is for. If that sentence is hard to write, the passage has no clear purpose: cut it or merge it. If the purpose belongs elsewhere, move the passage there. Then check the passage against the rules under [Audience](#audience) and [Structure](#structure).

## Audience

**Write for second-year undergraduates.** The reader is in the second year of a bachelor's degree in mathematics, physics or engineering, not at master's level.

**Explain concepts beyond that level.** A concept not taught by then, such as the $q$-ary entropy function, may be used if the text briefly says what it does, what it is for here, and where the reader can learn more.

**Support or expand non-obvious transitions.** Any logical transition that is not obvious to this reader needs either a reference that supports it, or an expansion into a sequence of finer steps.

## Structure

**Definition first, motivation second.** State the object, then explain why it matters. Special cases must follow from the definition by arithmetic, not appear as separate choices.

> Before: To get a tighter bound we pick a list size that balances the query term, namely $\ell := \ldots$
>
> After: Define $\ell := \vert D \vert^{c_2 - 1} / (\eta\rho)^{c_1}$. Smaller $\eta$ improves the query term and increases $\ell$ as $\eta^{-c_1}$.

**Define before use.** A symbol, term or regime is defined before the first sentence that relies on it. A forward reference names the section that defines it: "section [Status of the Conjecture](https://github.com/TritonVM/triton-vm/blob/master/specification/src/soundness.md#status-of-the-conjecture) derives this value".

**At most two logical transitions per paragraph.** A paragraph may go from A to B to C, never from A to B to C to D. A paragraph with more transitions is split, and each part must be intelligible on its own.

**At most two logical transitions per sentence.** Long sentences usually have more and must be split.

**Every paragraph and every sentence has a clear purpose.** If the purpose of one is murky, try deleting it. Then work out what needs to be said that is not said, and say that instead.

**Nothing is omitted or glossed over.** Read carefully for steps, conditions or caveats that should be stated but are missing, or that are passed over faster than they deserve.

## Claims

**Qualify scope exactly.** Each claim names the class of objects it is proven or conjectured for.

> Before: Corollary 7.7 extends this to interleaved codes of any width.
>
> After: Corollary 7.7 extends this to interleaved Reed-Solomon codes of any width.

**Label assumptions as assumptions.** Anything beyond what the cited source proves or conjectures goes into its own sentence, introduced as an assumption.

> The conjectured regime assumes this conjecture. It further assumes that the list size at distance $\delta$ is at most $\ell$, which BCIKS20 does not bound; …

**Keep a conjecture's form.** A conjecture is stated in the form its source gives it. If the chapter restricts it, the restriction is stated next to the citation: "BCIKS20, Conjecture 8.4, restricted to $\delta \leqslant r_\mathsf{E}$". Never attach a citation to a statement whose form comes from a different source.

**Constants that fit evidence are derived, not chosen.** When a constant must survive a published counterexample, show the inequality the counterexample forces and round up from it. Say which value the source suggested and whether the counterexample refutes it.

## Citations

**Every citation is a link plus a locator.**

> Before: through [BCGM25, Lemma 7.1], to affine families
>
> After: through [BCGM25, Lemma 7.1](https://eprint.iacr.org/2025/2051), to affine families

**Check the locator against the linked version.** Theorem numbers change between versions of a paper: BCIKS20 has the same conjecture as Conjecture 7.3 on ECCC and Conjecture 8.4 on ePrint. A locator matches the version the link points to.

## Notation

**Codes and protocol-level names use `\mathsf`.** Write $\mathsf{RS}_d$, $\varepsilon_\mathsf{fw}$, $r_\mathsf{E}$, never `\mathrm`.

**One symbol, one meaning.** A symbol with chapter-wide scope means one thing throughout. Two names for the same quantity are merged into one. When letters run out, change the font or the alphabet ($\mathsf{Ext}$, $\mathcal{A}$, $\mathbf{e}_i$, $\Phi$) rather than reuse a letter.

**Scoping rules.** Bound indices ($i$, $j$, $r$) and symbols local to one example, list, or translation table may be rebound, provided the scope is visible: the chapter says so once, and the local passage introduces the symbol afresh, as in "Their $D$ is a degree, not the domain".

## Prose

**No metaphor nouns.** Not *level*, not *target*, not *climb*. Name the quantity: the radius, the error, the number of bits. The exception is an established technical term, such as *security level*.

**Say what is counted.** "At most $n^{c_2}/(\eta\rho)^{c_1}$ exceptional challenges per line" says what is counted and per what. Avoid "small", "large" or "a few" where the quantity is known.

## Numbers

**Every number in a table is checked by code.** Constants and results tables sit between `<!-- … start -->` and `<!-- … stop -->` markers. A test reads them, compares constants with the code, and recomputes results to the printed precision (see `triton-vm:triton-vm/src/stark/soundness_doc.rs`).

**Prose quotes no unchecked number.** A number stated in the prose is either in a checked table or follows from table entries by stated arithmetic. When the tables change, search the prose for the old values.

## Mechanics of Editing Someone Else's Prose

**Edit words in place.** Change only the words that need changing. Do not reflow paragraphs, add or remove line breaks, or reformat untouched text.

**Report before fixing when asked to review.** "Review" and "validate" mean report only. Apply fixes only when asked to.

**Re-read before editing.** The author may have changed the file since it was last read. Edit the current text, not an earlier copy.
