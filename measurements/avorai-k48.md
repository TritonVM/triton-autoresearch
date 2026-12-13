# Measurements on avorai-k48

- CPU: 12th Gen Intel(R) Core(TM) i9-12900K
- Cores: 16
- Threads: 24
- RAM: 132375343104 bytes
- Kernel: 7.0.0-48-generic
- Transparent huge pages: `always [madvise] never`
- Rayon threads: 24
- Compiler: rustc 1.97.1 (8bab26f4f 2026-07-14)

The commits are those of tvm = triton-vm, tl = tasm-lib, tf = twenty-first and th = triton-autoresearch, which fixes the harness. log2 PH is the base-2 logarithm of the padded height. The last nine columns are the table heights of the workload: Prog = Program, Proc = Processor, OpSt = OpStack, Ram = Ram, JmpSt = JumpStack, Hash = Hash, Casc = Cascade, Lkup = Lookup, U32 = U32.

| # | Date | commits (tvm/tl/tf/th) | Time, caching (s, clock Hz) | Memory, caching (GB) | Time, frugal (s, clock Hz) | Memory, frugal (GB) | Proof size (bytes) | Max rows | log2 PH | Prog | Proc | OpSt | Ram | JmpSt | Hash | Casc | Lkup | U32 |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 2026-12-13 14:36 | 73e7c680 / 181b059d / dfc5ae84 / a5bb34e0-dirty | 73.51 (14264 Hz) | 57.50 | 70.51 (14872 Hz) | 13.82 | 790864 | 551418 | 20 | 116800 | 551418 | 545755 | 399836 | 551418 | 277262 | 65536 | 256 | 86412 |
| 2 | 2026-12-13 16:09 | a393abb0 / 4ba9446f / dfc5ae84 / a5bb34e0-dirty | 73.31 (14303 Hz) | 57.23 | 69.29 (15132 Hz) | 13.76 | 785104 | 540639 | 20 | 115990 | 538708 | 540639 | 398422 | 538708 | 276752 | 65536 | 256 | 87234 |
| 3 | 2026-12-13 16:23 | a393abb0 / 6cc50c47 / dfc5ae84 / a5bb34e0-dirty | 71.84 (14596 Hz) | 57.18 | 68.54 (15299 Hz) | 13.75 | 785624 | 541455 | 20 | 127810 | 527428 | 541455 | 398422 | 527428 | 283844 | 65536 | 256 | 87234 |
| 4 | 2026-12-13 16:35 | a393abb0 / 66e3060c / dfc5ae84 / a5bb34e0-dirty | 38.33 (13679 Hz) | 28.95 | 40.18 (13049 Hz) | 7.33 | 767096 | 521775 | 19 | 113500 | 509254 | 521775 | 386340 | 509254 | 269702 | 65536 | 256 | 79814 |
| 5 | 2026-12-13 17:09 | a393abb0 / 0f91dff7 / dfc5ae84 / a5bb34e0-dirty | 80.37 (13046 Hz) | 57.15 | 78.74 (13316 Hz) | 13.66 | 784464 | 538211 | 20 | 128760 | 524324 | 538211 | 397918 | 524324 | 284414 | 65536 | 256 | 87359 |
| 6 | 2026-12-13 17:24 | a393abb0 / 448e2dd6 / dfc5ae84 / a5bb34e0-dirty | 74.23 (14127 Hz) | 57.15 | 70.66 (14841 Hz) | 14.02 | 790664 | 537879 | 20 | 128760 | 523996 | 537879 | 397918 | 523996 | 284414 | 65536 | 256 | 87359 |
| 7 | 2026-12-13 17:56 | 73342ff8 / 5410b025 / dfc5ae84 / a5bb34e0-dirty | 71.36 (14695 Hz) | 57.19 | 69.85 (15012 Hz) | 13.74 | 795864 | 524775 | 20 | 126300 | 517276 | 524775 | 400438 | 517276 | 282938 | 65536 | 256 | 87359 |
| 8 | 2026-12-13 18:11 | 73342ff8 / 4fd5d6e8 / dfc5ae84 / a5bb34e0-dirty | 39.57 (13250 Hz) | 28.95 | 43.95 (11928 Hz) | 7.32 | 779336 | 519967 | 19 | 126400 | 512446 | 519967 | 398700 | 512446 | 277442 | 65536 | 256 | 80346 |
| 9 | 2026-12-14 00:01 | 808092b6 / 7f921708-dirty / dfc5ae84 / a5bb34e0-dirty | 32.04 (16366 Hz) | 28.41 | 35.33 (14841 Hz) | 7.01 | 760168 | 515195 | 19 | 126220 | 504554 | 515195 | 398764 | 504554 | 276278 | 65536 | 256 | 80295 |
