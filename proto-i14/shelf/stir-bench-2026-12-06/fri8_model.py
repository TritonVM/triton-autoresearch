# FRI with folding factor 8, coset leaves, 80 queries, inner padded height 2^20
# (FRI domain 2^23, code dimension 2^21). Per-leaf costs are measured from the
# STIR k=8 tasm verifier, which folds and hashes 8-value leaves the same way.
import math, re
B = '/tmp/claude-1000/s/914100077804/scratchpad/bench'
def prof(path):
    d = {}
    for line in open(path):
        cells = [c.strip() for c in line.split('|')]
        if len(cells) < 8 or not cells[1].startswith('·'): continue
        name = cells[1].lstrip('·')
        vals = [int(re.match(r'(\d+)', c).group(1)) for c in cells[2:7]]
        d.setdefault(name, vals)   # first occurrence = outermost, inclusive
    return d
F = prof(f'{B}/prof-fri2/1-vm.md'); S = prof(f'{B}/prof-ram-k8/1-vm.md')
p = 'tasmlib_verifier_stir_verify_k8_'
TABLES = ['Proc', 'OpSt', 'Ram', 'Hash', 'U32']
fri2 = F['tasmlib_verifier_fri_verify']
t, log2N, log2dim, k = 80, 23, 21, 8
lk = 3
rounds = math.ceil((log2dim - 7) / lk)            # same stopping rule as FRI 2
heights = [log2N - lk * (r + 1) for r in range(rounds)]   # Merkle tree heights
qr = t * rounds                                   # query-rounds
steps = t * sum(heights)
# STIR k=8 units
plain = S[p + 'plain_leaf_loop']; uniq = S[p + 'unique_loop']
n_plain = 80                                      # first call: one leaf per distinct index (upper bound)
n_all = 80 + 42 + 28 + 21 + 17                    # leaves of all calls
fold = [x / n_plain for x in plain]
book = [x / n_all for x in uniq]
trav = S[p + 'merkle_traverse']; mll = S[p + 'merkle_leaf_loop']
n_steps = trav[3] / 6
n_leaves = (mll[3] - trav[3]) / 6 / 4             # 4 permutations per 24-word leaf
leaf = [(a - b) / n_leaves for a, b in zip(mll, trav)]
step = [x / n_steps for x in trav]
check = [15, 15, 3, 0, 0]                         # compare the folded value with the next leaf
# FRI 2 parts that FRI 8 keeps, outside its query loop
outside = [a - b for a, b in zip(fri2, F['tasmlib_verifier_fri_verify_query_phase_main_loop'])]
bary = F['tasmlib_verifier_fri_barycentric_evaluation']
first_paths = F['tasmlib_verifier_fri_verify_fri_authentication_paths']
last_len = (1 << log2N) >> (lk * rounds)
outside = [o - f - b * (1 - last_len / 512) for o, f, b in zip(outside, first_paths, bary)]
model = [qr * (a + b + c + d) + steps * e + o
         for a, b, c, d, e, o in zip(fold, book, leaf, check, step, outside)]
print(f'rounds {rounds}, tree heights {heights}, last codeword {last_len}, merkle steps {steps}, leaves {qr}')
print('per query-round', {n: round(a + b + c + d) for n, a, b, c, d in zip(TABLES, fold, book, leaf, check)})
print('FRI 2 LDT ', dict(zip(TABLES, fri2)))
print('FRI 8 LDT ', {n: round(x) for n, x in zip(TABLES, model)})
fri2_v2 = dict(Proc=586282, OpSt=454019, Ram=618978, Hash=460826, U32=242448)
v2 = {}
for n, a, b in zip(TABLES, fri2, model):
    # two verifications; U32 deduplicates identical operations, so once
    v2[n] = fri2_v2[n] + (1 if n == 'U32' else 2) * (b - a)
print('FRI 8 workload', {n: round(x) for n, x in v2.items()})
