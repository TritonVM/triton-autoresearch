# I17: Bit-reversed or rotated order of Merkle leafs

- Date: 2026-12-22
- Source / specification: the driver (bit-reversed order), agent (rotated
  order); no specification was written
- Branch: none. Neither order was implemented
- Rejected by: the driver, before implementation, on the estimates below
- Reason: neither order shortens an authentication path. Both add rows to the
  recursive verifier, which degrades the maximal row count $H$, and their
  estimated savings in prover time are below the noise margin.

## Definitions

Let $N = 2^n$ be the length of the low-degree test domain, $g$ its generator,
$s$ its offset, and $T$ the length of the trace domain. The row with exponent
$e$ belongs to the point $s \cdot g^e$. An order of the leafs assigns an
exponent $e$ to every leaf index $i$, with $0 \leqslant i < N$:

- *natural*: $e = i$. This is the order in use.
- *bit-reversed*: $e$ is $i$ with its $n$ bits in reverse order.
- *rotated*: $e = c + (N/T) \cdot j$, with $c = \lfloor i / T \rfloor$ and
  $j = i \bmod T$. The $n$ bits of $i$ are rotated cyclically.

For $N = 8$ and $T = 4$, the exponents of leafs 0 to 7 are
0, 4, 2, 6, 1, 5, 3, 7 in bit-reversed order and 0, 2, 4, 6, 1, 3, 5, 7 in
rotated order. In both, the rows of one coset of the trace domain are
consecutive leafs and form a subtree.

## Evidence

The numbers are for the candidate of idea I14: padded height $2^{19}$,
$T = 2^{19}$, $N = 2^{22}$, 84 first-round queries, and a workload that
verifies two proofs. Its metrics are those of the report of 2026-12-19 on the
branch `autoresearch-i14`.

- **Authentication paths: no saving.** Bit-reversed order saves paths where a
  query opens a whole coset, since the coset is then a subtree. STIR's trees
  have this saving already: `StirMerkleTree::stack` in `triton-vm` hashes the
  $k$ values of a coset into one leaf. The main, auxiliary and quotient trees
  open one row per query, so they have no coset to group. Since the queries
  are uniform and an order is a bijection, the distribution of the size of the
  authentication structures does not change either.
- **Maximal row count: degrades.** The recursive verifier needs both $i$, for
  the path, and $e$, for the point. These are estimates from instruction
  counts, for $2 \cdot 84 = 168$ queries.
  - Rotated: about 6 instructions and 4 OpStack rows per conversion, with one
    or two conversions per query. That is 672 to 1344 more rows in the OpStack
    Table, the bottleneck with 518183 rows.
  - Bit-reversed: about 10 cycles per bit and 22 bits per query, or 37000
    cycles. The Processor Table grows from 506654 to about 544000 rows, which
    exceeds $2^{19} = 524288$ and doubles the padded height.
- **Prover time: neutral.** On the frugal path, the prover hashes one coset at
  a time and writes the digests with stride $N/T = 8$. A separate benchmark
  wrote 8 cosets of $2^{19}$ digests with 4 threads: 49 ms with the stride,
  18 ms contiguously. For the main and auxiliary trees together, that is about
  0.06 s of 32.63 s, or 0.2 %. The noise margin is 3 %.
- **Peak memory, frugal: at most 2 %, by estimate.** With consecutive cosets,
  the prover can compute the parents of a coset's leafs and discard the leafs
  before it hashes the next coset. It then holds 20 MiB of leafs instead of
  160 MiB. This lowers the peak only if the peak occurs while a tree is built.
  Discarded leafs must also be recomputed for the openings, which adds up to
  1.2 s (3.7 %) of prover time.
- **Proof size: neutral**, by the first item.

## What was tried

Neither order was tried. A related change was: writing the digests directly
into the tree instead of copying them from a separate list, which avoids
160 MiB per tree in natural order. Over three runs per side with 4 threads,
the mean peak on the frugal path was 6.990 GB before and 7.010 GB after the
change, with byte-identical proofs. Runs of the same binary differed by up to
2.8 %, so this excludes no gain of about 1 %. It suggests, without proving it,
that the peak does not occur while a tree is built.

## Reopen if

One of the following holds.

- The verifier opens whole cosets of rows in the main, auxiliary or quotient
  tree. Even then, hashing a coset into one leaf saves the same paths.
- An instruction gives $e$ from $i$, or $s \cdot g^e$ from $i$, without
  additional rows in the bottleneck table.
- A profile shows that the peak memory on the frugal path occurs while a
  Merkle tree is built.
