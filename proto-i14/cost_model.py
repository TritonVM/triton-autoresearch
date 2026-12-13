"""Cost model of the revealed-row processing in StarkVerify, per instruction set.

Calibrated on the VM profile of I16's candidate (profiles/2-vm.md, one StarkVerify).
Table costs per instruction: Processor 1 row; OpStack |stack-height change|;
Ram one row per word read or written.
"""
from math import ceil

Q = 84                 # first-round queries
B = 380                # main columns (base field), incl. 231 degree-lowering
X = 91                 # aux columns (extension field)
XW = 3 * X             # aux words

# Whole-verifier totals of one StarkVerify (2-vm.md) and V2 overheads (V2 = 2 * verif + ovh)
TOT = dict(P=299_812, O=273_729, R=318_695)
V2_OVH = dict(P=599_682 - 2 * 299_812, O=547_499 - 2 * 273_729, R=637_396 - 2 * 318_695)
LIMIT = 2 ** 19

# Per-query baseline of the parts that change (profile / 84):
#   hashing snippets of main and aux rows, and the inner product with the weights.
BASE = dict(
    P=5_124 / Q + 4_200 / Q + 40_320 / Q,       # 61 + 50 + 480
    O=2_688 / Q + 2_856 / Q + 504 / Q,          # 32 + 34 + 6
    R=31_920 / Q + 22_932 / Q + 173_544 / Q,    # 380 + 273 + 2066
)
assert round(BASE["R"]) == 2_719 and 173_544 / Q == 4 * B + 6 * X

# One-time costs per verification that univariate batching changes
SAMPLE_COL_W = dict(P=890, O=3_189, R=1_442)     # sample 480 column weights -> 1 indeterminate
SAMPLE_CON_W = dict(P=1_130, O=4_069, R=1_842)   # sample 613 constraint weights (option C)
SAMPLE_ONE = dict(P=20, O=10, R=0)               # sampling one X indeterminate (estimate)
OOD_IP = dict(P=960, O=12, R=5_652)              # inner product of the two OOD rows (471 X each)
CON_IP = dict(P=620, O=5, R=3_678)               # inner product of 613 constraint values with weights

SETUP = dict(P=10, O=12, R=0)   # per query: place indeterminate and accumulator (estimate)
HASH_OVH = 23                   # fixed cycles of absorb_multiple_static_size_n (profile: 61 - 38)


def per_query(name):
    """Per-query cost (P, O, R) of hashing main+aux rows and batching them."""
    if name in ("P", "U"):     # dot_step; U: same loop on powers stored in RAM
        return dict(BASE)
    hash_mem = dict(P=5_124 / Q + 4_200 / Q, O=2_688 / Q + 2_856 / Q, R=B + XW)
    if name.startswith("H"):   # Horner from RAM, k base coeffs or k/3 ext coeffs per instruction
        k = int(name[1:])
        ip = ceil(B / k) + ceil(X / max(1, k // 3)) + 9
        return dict(P=hash_mem["P"] + ip, O=hash_mem["O"] + 6, R=hash_mem["R"] + B + XW)
    ch_b, ch_x = ceil(B / 10), ceil(X / 3)      # 10-word chunks of main; 3-X (9-word) chunks of aux
    if name == "F":            # funky set as written: per 90 words, 57 (base) or 37 (ext) instructions
        p = B / 90 * 57 + XW / 90 * 37
        return dict(P=p + SETUP["P"] + 2 * HASH_OVH, O=SETUP["O"], R=0)
    if name == "D":            # divine-overwrite 10, absorb in place, 2x horner5b | xxxhorner
        return dict(P=4 * ch_b + 3 * ch_x + SETUP["P"] + 2 * HASH_OVH, O=SETUP["O"], R=0)
    if name == "D1":           # as D with one horner10b
        return dict(P=3 * ch_b + 3 * ch_x + SETUP["P"] + 2 * HASH_OVH, O=SETUP["O"], R=0)
    if name in ("M", "N"):     # one fused instruction per chunk: read (RAM | divine), absorb, Horner
        return dict(P=ch_b + ch_x + SETUP["P"] + 2 * HASH_OVH, O=SETUP["O"],
                    R=(B + XW) if name == "M" else 0)
    raise ValueError(name)


def verif(name, con_univariate=False):
    pq = per_query(name)
    t = {k: TOT[k] + Q * (pq[k] - BASE[k]) for k in TOT}
    if name == "P":
        return t
    if name == "U":   # compute 471 powers, write them to RAM: ~8 cycles, 3 writes each
        t["P"] += 471 * 8
        t["R"] += 471 * 3
    for k in t:
        t[k] += SAMPLE_ONE[k] - SAMPLE_COL_W[k]
    if name not in ("P", "U"):
        w = 2 if name.startswith("H") and int(name[1:]) >= 6 else 1   # X coeffs per instruction
        t["P"] += 2 * (ceil(471 / w) + 9) - OOD_IP["P"]
        t["R"] += 2 * 3 * 471 - OOD_IP["R"]
    if con_univariate:
        for k in t:
            t[k] += SAMPLE_ONE[k] - SAMPLE_CON_W[k]
        t["R"] += 3 * 613 - CON_IP["R"]
    return t


NAMES = dict(
    P="predecessor (I16)",
    U="univariate, dot_step on stored powers",
    H1="b/x_horner_step from RAM (Ferdinand)",
    H3="Horner from RAM, 3 B | 1 X per instr",
    H6="Horner from RAM, 6 B | 2 X per instr",
    F="funky set as written",
    D="divine 10, absorb in place, 2 Horner",
    D1="divine 10, absorb in place, 1 Horner",
    M="fused read_mem+absorb+Horner (RAM)",
    N="fused divine+absorb+Horner (ND)",
)

if __name__ == "__main__":
    hdr = f"{'set':4} {'description':40} {'Proc/verif':>10} {'V2 Proc':>8} {'V2 OpSt':>8} {'V2 Ram':>8} {'V2 H':>8} {'margin':>8}"
    for con in (False, True):
        print(f"\nconstraint weights univariate: {con}\n{hdr}")
        for n in NAMES:
            t = verif(n, con and n not in ("P", "U"))
            v2 = {k: 2 * t[k] + V2_OVH[k] for k in t}
            h = max(v2.values())
            print(f"{n:4} {NAMES[n]:40} {t['P']:10.0f} {v2['P']:8.0f} {v2['O']:8.0f} {v2['R']:8.0f} {h:8.0f} {LIMIT - h:8.0f}")
    # self-check: the predecessor reproduces the measured V2 heights
    v2 = {k: 2 * verif("P")[k] + V2_OVH[k] for k in TOT}
    assert (round(v2["P"]), round(v2["O"]), round(v2["R"])) == (599_682, 547_499, 637_396)
