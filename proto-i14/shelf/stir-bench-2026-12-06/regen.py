# Write the values that the soundness test computes into the results table of
# stir-soundness.md, keeping each cell's number of decimals.
import re, subprocess, sys, os
os.chdir('/home/alan/repos/stir-worktrees/triton-vm')
env = dict(os.environ, CARGO_BUILD_TARGET='x86_64-unknown-linux-gnu',
           CARGO_TARGET_DIR='/home/alan/repos/stir-worktrees/.target-tvm')
out = subprocess.run(['cargo', 'test', '--release', '-p', 'triton-vm', '--lib',
                      'soundness_chapter_agrees'], capture_output=True, text=True, env=env).stdout
if 'test result: ok' in out:
    print('agrees'); sys.exit(0)
m = re.search(r"result `(\w+)`: chapter says .*?\n(.*?)\nnote:", out, re.S)
if not m:
    print(out[-3000:]); sys.exit(1)
computed = {}
for line in m.group(2).splitlines():
    k, _, v = line.partition(': ')
    computed[k] = [float(x) for x in v.split(' | ')]
p = 'specification/src/stir-soundness.md'
lines = open(p).read().split('\n')
changed = 0
for i, line in enumerate(lines):
    mm = re.match(r"\| `(\w+)` \|", line)
    if not mm or mm.group(1) not in computed: continue
    cells = line.split('|')
    vals = computed[mm.group(1)]
    num = [j for j, c in enumerate(cells) if re.fullmatch(r"\s*-?\d+(\.\d+)?\s*", c)]
    if len(num) != len(vals): continue
    for j, v in zip(num, vals):
        c = cells[j].strip(); dec = len(c.split('.')[1]) if '.' in c else 0
        cells[j] = f" {v:.{dec}f} "
    new = '|'.join(cells)
    if new != line: lines[i] = new; changed += 1
open(p, 'w').write('\n'.join(lines))
print('changed rows', changed)
