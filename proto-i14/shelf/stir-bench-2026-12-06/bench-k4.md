# Measurements on bench-k4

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
| 1 | 2026-12-06 21:27 | b2244985-dirty / d85b7bc0-dirty / 9b0530d1 / 349454b0 | 81.49 (12867 Hz) | 54.96 | 77.76 (13486 Hz) | 13.27 | 762568 | 734648 | 20 | 116590 | 559448 | 495035 | 734648 | 559448 | 270146 | 65536 | 256 | 73804 |
| 2 | 2026-12-06 21:58 | b2244985-dirty / d85b7bc0-dirty / 9b0530d1 / 349454b0 | 83.45 (12565 Hz) | 54.97 | 79.82 (13137 Hz) | 13.30 | 762568 | 734648 | 20 | 116590 | 559448 | 495035 | 734648 | 559448 | 270146 | 65536 | 256 | 73804 |
| 3 | 2026-12-06 22:06 | b2244985-dirty / d85b7bc0-dirty / 9b0530d1 / 349454b0 | 77.44 (13540 Hz) | 55.03 | 73.12 (14341 Hz) | 13.54 | 762568 | 734648 | 20 | 116590 | 559448 | 495035 | 734648 | 559448 | 270146 | 65536 | 256 | 73804 |
