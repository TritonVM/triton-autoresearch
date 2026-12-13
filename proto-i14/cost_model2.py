"""Cost model v2: variants of univariate batching with new instructions.

Calibrated on I16's profile (2-vm.md): one StarkVerify; V2 = 2 * verif + overhead.
Per instruction: Processor 1 row; OpStack |height change|; Ram one row per word.
No pre-computed powers: every Horner step keeps only alpha on the stack, so a step
over k coefficients has degree k + 1 in the stack registers (before the deselector).
"""
from math import ceil
from itertools import product

Q, B, X = 84, 380, 91
XW = 3 * X
LIMIT = 2 ** 19
TOT = dict(P=299_812, O=273_729, R=318_695)
V2_OVH = dict(P=58, O=41, R=6)

# measured per query: hashing snippets (main, aux) and the inner product
HASH_SNIPPETS = dict(P=(5_124 + 4_200) / Q, O=(2_688 + 2_856) / Q, R=(31_920 + 22_932) / Q)
INNER = dict(P=40_320 / Q, O=504 / Q, R=173_544 / Q)
BASE = {k: HASH_SNIPPETS[k] + INNER[k] for k in TOT}

# one-time per verification
SAMPLE_COL_W = dict(P=890, O=3_189, R=1_442)   # sampling 480 weights, replaced by one alpha
SAMPLE_ONE = dict(P=20, O=10, R=0)
OOD_IP = dict(P=960, O=12, R=5_652)            # two OOD rows, 471 X each, xx_dot_step

SETUP = dict(P=10, O=12)        # per query, per design: place alpha and accumulator (estimate)
AUX_CHUNKS = ceil(X / 3)        # aux row padded to 10-word chunks of 3 X + 1 zero: 31
MAIN_CHUNKS = ceil(B / 10)      # 38


def design_H(kb, kx):
    """Horner instruction reads kb B (or kx X) coefficients from RAM; rows hashed by sponge_absorb_mem."""
    p = HASH_SNIPPETS["P"] + ceil(B / kb) + ceil(X / kx) + 9
    return dict(P=p, O=HASH_SNIPPETS["O"] + 6, R=2 * (B + XW)), \
        dict(ood_kx=kx, deg=max(kb, kx) + 1, new=f"b_horner{kb}, x_horner{kx} (RAM)")


def design_S(src, kb, kx):
    """Per 10-word chunk: load (RAM-overwrite or divine-overwrite), sponge_absorb_inplace,
    then Horner from the stack: ceil(10/kb) instructions (main) or ceil(3/kx) (aux).
    Sponge padding: one extra load of a constant chunk + absorb per row."""
    main = MAIN_CHUNKS * (2 + ceil(10 / kb)) + 2
    aux = AUX_CHUNKS * (2 + ceil(3 / kx)) + 2
    ram = (MAIN_CHUNKS + AUX_CHUNKS + 2) * 10 if src == "ram" else 0
    return dict(P=main + aux + SETUP["P"], O=SETUP["O"], R=ram), \
        dict(ood_kx=kx, deg=max(kb, kx) + 1,
             new=f"{src}_overwrite10, absorb_inplace, b_horner{kb}, x_horner{kx} (stack)")


def design_fused(src, horner_separate):
    """Fused load+absorb (+Horner unless separate) per chunk."""
    per = 2 if horner_separate else 1
    main = MAIN_CHUNKS * per + 1
    aux = AUX_CHUNKS * per + 1
    ram = (MAIN_CHUNKS + AUX_CHUNKS + 2) * 10 if src == "ram" else 0
    return dict(P=main + aux + SETUP["P"], O=SETUP["O"], R=ram), \
        dict(ood_kx=3, deg=11,
             new=f"{src}_absorb" + ("+horner10b/3x" if not horner_separate else ", b_horner10, x_horner3"))


def design_F():
    """Funky set as written; costs from its schedule, corrected: per 90 words."""
    p = B / 90 * 57 + XW / 90 * 37 + 2 * 23 + SETUP["P"]
    return dict(P=p, O=SETUP["O"], R=0), dict(ood_kx=3, deg=4, new="shift_divine i, absorb_inplace, xxxhorner, bbbhorner{0,3,6}")


def verif(pq, meta):
    t = {k: TOT[k] + Q * (pq[k] - BASE[k]) for k in TOT}
    for k in t:
        t[k] += SAMPLE_ONE[k] - SAMPLE_COL_W[k]
    kx = meta["ood_kx"]
    t["P"] += 2 * (ceil(471 / kx) + 9) - OOD_IP["P"]
    t["R"] += 2 * 3 * 471 - OOD_IP["R"]
    return {k: 2 * t[k] + V2_OVH[k] for k in t}


def all_designs():
    for kb, kx in product((1, 2, 3, 5, 6, 10), (1, 2, 3)):
        yield f"H{kb}/{kx}", *design_H(kb, kx)
    for src, kb, kx in product(("ram", "div"), (2, 5, 10), (1, 3)):
        yield f"S-{src}{kb}/{kx}", *design_S(src, kb, kx)
    for src, sep in product(("ram", "div"), (True, False)):
        yield f"FU-{src}{'-sep' if sep else ''}", *design_fused(src, sep)
    yield "F", *design_F()


if __name__ == "__main__":
    rows = [(n, verif(pq, m), m) for n, pq, m in all_designs()]
    rows.sort(key=lambda r: (max(r[1].values()), r[2]["deg"]))
    print(f"{'design':14} {'deg':>3} {'V2 Proc':>8} {'V2 OpSt':>8} {'V2 Ram':>8} {'H':>8} {'bottleneck':>10}  new instructions")
    for n, v, m in rows:
        h = max(v.values())
        bn = max(v, key=v.get)
        print(f"{n:14} {m['deg']:3} {v['P']:8.0f} {v['O']:8.0f} {v['R']:8.0f} {h:8.0f} {dict(P='Proc', O='OpStack', R='Ram')[bn]:>10}  {m['new']}")


def design_HL(kb, kx):
    """As H, but rows hashed inline: sponge_absorb_mem per 10 words, padding chunk absorbed from
    a constant in RAM (aux row needs 1 extra instruction for its 3-word remainder)."""
    pq, meta = design_H(kb, kx)
    hash_p = (MAIN_CHUNKS + 1) + (ceil(XW / 10) + 2)
    pq = dict(P=pq["P"] - HASH_SNIPPETS["P"] + hash_p, O=6 + 10, R=pq["R"] + 20)
    return pq, dict(meta, new=meta["new"] + ", inline hashing")


def design_FU5(src):
    """Fused load+absorb+horner5 per half chunk: two instructions per 10-word main chunk."""
    pq, meta = design_fused(src, False)
    pq = dict(pq, P=pq["P"] + MAIN_CHUNKS)
    return pq, dict(meta, deg=6, new=f"{src}_absorb+horner5b (2 per chunk), +x_horner3")


if __name__ == "__main__":
    print("\nextra variants")
    for n, (pq, m) in [("HL5/3", design_HL(5, 3)), ("HL6/3", design_HL(6, 3)), ("HL10/3", design_HL(10, 3)),
                       ("FU5-ram", design_FU5("ram")), ("FU5-div", design_FU5("div"))]:
        v = verif(pq, m)
        print(f"{n:14} {m['deg']:3} {v['P']:8.0f} {v['O']:8.0f} {v['R']:8.0f} {max(v.values()):8.0f}  {m['new']}")
