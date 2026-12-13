# Measurements on bench

- CPU: 12th Gen Intel(R) Core(TM) i9-12900K
- Cores: 16
- Threads: 24
- RAM: 132375367680 bytes
- Kernel: 7.0.0-44-generic
- Transparent huge pages: `always [madvise] never`
- Rayon threads: 24
- Compiler: rustc 1.97.1 (8bab26f4f 2026-07-14)

The commits are those of tvm = triton-vm, tl = tasm-lib, tf = twenty-first and th = triton-autoresearch, which fixes the harness. log2 PH is the base-2 logarithm of the padded height. The last nine columns are the table heights of the workload: Prog = Program, Proc = Processor, OpSt = OpStack, Ram = Ram, JmpSt = JumpStack, Hash = Hash, Casc = Cascade, Lkup = Lookup, U32 = U32.

| # | Date | commits (tvm/tl/tf/th) | Time, caching (s, clock Hz) | Memory, caching (GB) | Time, frugal (s, clock Hz) | Memory, frugal (GB) | Proof size (bytes) | Max rows | log2 PH | Prog | Proc | OpSt | Ram | JmpSt | Hash | Casc | Lkup | U32 |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 2026-12-06 21:16 | 2eb529e6 / 8d0c3d7c / 9b0530d1 / 738b487a | 72.69 (14426 Hz) | 56.01 | 68.92 (15214 Hz) | 13.43 | 1115720 | 618978 | 20 | 112260 | 586282 | 454019 | 618978 | 586282 | 460826 | 65536 | 256 | 242448 |
| 2 | 2026-12-06 21:50 | 2eb529e6 / 8d0c3d7c / 9b0530d1 / 738b487a | 72.90 (14384 Hz) | 55.94 | 76.09 (13781 Hz) | 13.44 | 1115720 | 618978 | 20 | 112260 | 586282 | 454019 | 618978 | 586282 | 460826 | 65536 | 256 | 242448 |
