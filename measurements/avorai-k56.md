# Measurements on avorai-k56

- CPU: 12th Gen Intel(R) Core(TM) i9-12900K
- Cores: 16
- Threads: 24
- RAM: 132375339008 bytes
- Kernel: 7.0.0-56-generic
- Transparent huge pages: `always [madvise] never`
- Rayon threads: 24
- Compiler: rustc 1.97.1 (8bab26f4f 2026-07-14)

The commits are those of tvm = triton-vm, tl = tasm-lib, tf = twenty-first and th = triton-autoresearch, which fixes the harness. log2 PH is the base-2 logarithm of the padded height. The last nine columns are the table heights of the workload: Prog = Program, Proc = Processor, OpSt = OpStack, Ram = Ram, JmpSt = JumpStack, Hash = Hash, Casc = Cascade, Lkup = Lookup, U32 = U32.

| # | Date | commits (tvm/tl/tf/th) | Time, caching (s, clock Hz) | Memory, caching (GB) | Time, frugal (s, clock Hz) | Memory, frugal (GB) | Proof size (bytes) | Max rows | log2 PH | Prog | Proc | OpSt | Ram | JmpSt | Hash | Casc | Lkup | U32 |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 2026-12-28 17:52 | 2792b852 / 4ebb4e27 / 48c9147c / bad46529 | 30.92 (16958 Hz) | 28.41 | 33.16 (15810 Hz) | 7.01 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |
| 2 | 2026-12-28 18:04 | 08dd89bc / d08fb219 / 48c9147c / bad46529 | 16.33 (16048 Hz) | 16.21 | 17.95 (14606 Hz) | 4.81 | 920288 | 249965 | 18 | 50020 | 229955 | 190917 | 100510 | 229955 | 249965 | 65536 | 256 | 135565 |
| 3 | 2026-12-28 18:15 | 2792b852 / 4ebb4e27 / 48c9147c / bad46529 | 31.07 (16876 Hz) | 28.41 | 32.78 (15993 Hz) | 7.20 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |
| 4 | 2026-12-28 18:23 | 2792b852 / 4ebb4e27 / 48c9147c / bad46529 | 31.11 (16852 Hz) | 28.38 | 33.00 (15889 Hz) | 7.01 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |
| 5 | 2026-12-28 18:35 | 08dd89bc / d08fb219 / 48c9147c / bad46529 | 16.60 (15792 Hz) | 16.16 | 18.14 (14450 Hz) | 4.94 | 920288 | 249965 | 18 | 50020 | 229955 | 190917 | 100510 | 229955 | 249965 | 65536 | 256 | 135565 |
| 6 | 2026-12-28 18:47 | 2792b852 / 4ebb4e27 / 48c9147c / bad46529 | 30.80 (17021 Hz) | 28.43 | 33.06 (15857 Hz) | 7.00 | 757408 | 518183 | 19 | 127900 | 506654 | 518183 | 397742 | 506654 | 277286 | 65536 | 256 | 153249 |
