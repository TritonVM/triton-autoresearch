import random, math
def auth_nodes(height, leaves):
    # number of digests in a deduplicated authentication structure
    nodes = {(1 << height) + l for l in leaves}
    count = 0
    while nodes:
        if min(nodes) == 1: break
        parents = set()
        for n in nodes:
            if n ^ 1 not in nodes: count += 1
            parents.add(n >> 1)
        # a sibling counted twice? n^1 not in nodes -> counted once per n; fine
        nodes = parents
    return count
def fri2(log2N, rounds, t=80, trials=200):
    tot = 0
    for _ in range(trials):
        a = [random.randrange(1 << log2N) for _ in range(t)]
        words = 0
        # round 0: a-values, tree of 2^log2N single-xfe leaves
        words += 3 * t + 5 * auth_nodes(log2N, a)
        for r in range(rounds):
            n = log2N - r
            b = [(x + (1 << (n - 1))) % (1 << n) for x in a]
            words += 3 * t + 5 * auth_nodes(n, b)
        tot += words
    last = (1 << log2N) >> rounds
    return tot / trials + 3 * last  # plus last codeword (and its polynomial ~ deg)
def frik(log2N, k, rounds, t=80, trials=200):
    lk = int(math.log2(k)); tot = 0
    for _ in range(trials):
        idx = [random.randrange(1 << log2N) for _ in range(t)]
        words = 0
        for r in range(rounds):
            n = log2N - lk * r          # domain size of round r
            leaves = {i % (1 << (n - lk)) for i in idx}   # coset leaves
            words += 3 * k * len(leaves) + 5 * auth_nodes(n - lk, leaves)
        tot += words
    last = (1 << log2N) >> (lk * rounds)
    return tot / trials + 3 * last
log2N = 23
print("FRI2 LDT words", round(fri2(log2N, 14)))
for k in (4, 8, 16):
    r = math.ceil((21 - 7) / math.log2(k))
    print(f"FRI{k} rounds {r}, last {2**23 >> int(math.log2(k))*r}, LDT words {round(frik(log2N, k, r))}")
