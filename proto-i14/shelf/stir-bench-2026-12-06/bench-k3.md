# Measurements on bench-k3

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
| 1 | 2026-12-06 21:34 | b2244985-dirty / d85b7bc0-dirty / 9b0530d1 / 349454b0 | 71.30 (14706 Hz) | 55.08 | 70.21 (14935 Hz) | 13.57 | 768216 | 700102 | 20 | 116130 | 537678 | 463895 | 700102 | 537678 | 277676 | 65536 | 256 | 85859 |
| 2 | 2026-12-06 22:14 | b2244985-dirty / d85b7bc0-dirty / 9b0530d1 / 349454b0 | 82.91 (12647 Hz) | 55.05 | 72.02 (14559 Hz) | 13.31 | 768216 | 700102 | 20 | 116130 | 537678 | 463895 | 700102 | 537678 | 277676 | 65536 | 256 | 85859 |
