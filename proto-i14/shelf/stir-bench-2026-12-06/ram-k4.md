# Measurements on ram-k4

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
| 1 | 2026-12-06 23:23 | b2244985-dirty / d85b7bc0-dirty / 9b0530d1 / 349454b0-dirty | 74.20 (14131 Hz) | 55.11 | 82.41 (12724 Hz) | 13.61 | 734440 | 626868 | 20 | 116750 | 585176 | 543687 | 626868 | 585176 | 262290 | 65536 | 256 | 71086 |
