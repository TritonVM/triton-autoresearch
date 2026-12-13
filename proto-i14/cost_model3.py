"""Powers of alpha on the stack. Stack: alpha, alpha^2, alpha^3 (9), acc (3), ptr (1) = 13 of 16.
Reads land in hv0..hv5 and the 3 free stack slots: at most 9 words per instruction.
Degree: every power alpha^e, e <= 6, is a product of at most two stored powers."""
from math import ceil
import cost_model2 as c

def design_P(kb, kx, setup_o):
    # degree of acc*alpha^k + sum c_j alpha^(k-1-j) with alpha, alpha^2, alpha^3 stored
    deg = lambda k: 1 + ceil(k / 3)          # products of stored powers, times one read value or acc
    hash_p = (c.MAIN_CHUNKS + 1) + (ceil(c.XW / 10) + 2)
    p = hash_p + ceil(c.B / kb) + ceil(c.X / kx) + 14
    return dict(P=p, O=10 + setup_o, R=2 * (c.B + c.XW) + 20), \
        dict(ood_kx=kx, deg=max(deg(kb), deg(kx)), new=f"b_horner{kb}, x_horner{kx}, powers on stack")

for kb, kx in [(3, 1), (3, 2), (3, 3), (6, 1), (6, 2), (6, 3), (9, 3)]:
    for setup_o in (26, 12):
        pq, m = design_P(kb, kx, setup_o)
        v = c.verif(pq, m)
        print(f"P{kb}/{kx} setupO={setup_o:2} deg {m['deg']} Proc {v['P']:.0f} OpSt {v['O']:.0f} Ram {v['R']:.0f} H {max(v.values()):.0f}")
