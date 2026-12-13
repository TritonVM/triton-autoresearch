import re, math
def load(p):
    d={}
    for line in open(p):
        m=re.match(r'\s*(\d+)\s+(\d+)\s+(\S*)$',line)
        if m: d[m.group(3).replace('tasmlib_verifier_stir_verify_','')]=(int(m.group(1)),int(m.group(2)))
    return d
F=load('prof_fused.txt')
emu=F['x_fold_step_0'][0]+F['x_fold_step_1'][0]
total4=125281-emu
# STIR parameters per k (LPH=14, conjectured, t0=84)
P={4:dict(t=[84,56,42,33],depth=[15,14,13,12],n=[88,58,44],deg1=112),
   8:dict(t=[84,42,28],depth=[14,13,12],n=[88,45],deg1=57),
   16:dict(t=[84,33],depth=[13,12],n=[96],deg1=122)}
def counts(k):
    p=P[k]; L=sum(p['t']); Q=L-p['t'][0]; N=sum(p['n'])
    lev=sum(a*b for a,b in zip(p['t'],p['depth']))
    hints=L+3*k*Q+6*N
    return L,Q,N,lev,hints,p
L4,Q4,N4,lev4,h4,p4=counts(4)
c=lambda name:F[name][0]
unit=dict(
 accept_out=c('accept_out')/84, accept=c('accept')/(L4-84), sample=(c('sample_loop')+c('sample_loop_out'))/L4,
 unique=(c('unique_loop_plain')+c('unique_loop_quotiented'))/L4,
 plain=c('plain_leaf')/84-4, quot=c('quotiented_leaf')/Q4-4,
 tv=c('tv_loop')/Q4-4, tq=c('tq_loop')/Q4-4, inv=c('inverse_sum_loop')/Q4, node=c('node_loop')/L4,
 merkle=c('merkle_leaf_loop')/L4, dot=c('dot4_loop')/(2*N4+2*p4['deg1']+L4),
 powers=c('powers_loop')/max(max(p4['n']),p4['deg1']), absorb=c('absorb_loop')/h4)
def parts(k):
    L,Q,N,lev,h,p=counts(k); lg=math.log2(k); extra_hash={4:0,8:1,16:4}[k]
    d={
     'sampling': unit['accept_out']*84+unit['accept']*(L-84)+unit['sample']*L,
     'unique_loop': unit['unique']*L,
     'fold, first call': (unit['plain']-4+2*lg)*84,
     'fold, later calls': (unit['quot']-4+2*lg)*Q,
     'γ-sums TV, TQ': (unit['tv']+unit['tq'])*Q,
     'x_fold_step (1 cycle each)': k*84+k*Q+2*k*Q,
     'SW (inverse_sum_loop)': unit['inv']*Q,
     'node_loop': unit['node']*L,
     'leaf hash': (unit['merkle']+extra_hash)*L,
     'merkle_step': 2*lev,
     'dot products (A, M, P, H, S2)': unit['dot']*(2*N+2*p['deg1']+L),
     'powers of γ': unit['powers']*max(max(p['n']),p['deg1']),
     'hint absorption': unit['absorb']*h,
    }
    return d
base4=sum(parts(4).values())
rest4=total4-base4
calls4=4
for k in (4,8,16):
    d=parts(k); calls=len(P[k]['t'])
    d['rest (per call, scaled from k=4)']=rest4*calls/calls4
    tot=sum(d.values())
    print(f"STIR k={k}: total {tot:,.0f}")
    for a,b in d.items(): print(f"   {a:38s}{b:9,.0f}")
print("units",{a:round(b,2) for a,b in unit.items()}, "rest4",round(rest4))
# FRI model (reconstructed, reproduces 97.3/76.7/71.2/86.9)
FR={2:dict(r=8,lev=8400,fin=512),4:dict(r=4,lev=4032,fin=512),8:dict(r=3,lev=2772,fin=256),16:dict(r=2,lev=1848,fin=512)}
def fri(k,fused):
    f=FR[k]; qr=84*f['r']; absorbs=(3*k)//10+1
    fold=(32+2*math.log2(k)+k) if fused else 10+14*k
    final=(40-23.4+1+5/16) if fused else 40
    d={'per query-round overhead + hashing':qr*(22+10*(absorbs-1)),'fold':qr*fold,'merkle_step':2*f['lev'],
       'final word':final*f['fin']+(40 if fused else 0),'sampling':5200,'rest':5500+1125*f['r']}
    return d
for k in (2,4,8,16):
    a=sum(fri(k,False).values()); b=sum(fri(k,True).values())
    print(f"FRI k={k}: no instr {a:,.0f}  fused {b:,.0f}", {x:round(y) for x,y in fri(k,True).items()})

print("\n==== revised ====")
def stir(k,fused):
    L,Q,N,lev,h,p=counts(k); lg=math.log2(k)
    d=parts(k); d['rest (per call, scaled from k=4)']=rest4*len(p['t'])/4
    if not fused:
        for x in ('fold, first call','fold, later calls','γ-sums TV, TQ','x_fold_step (1 cycle each)'): d.pop(x)
        d['per-point weights, first call (10+13k)']=(10+13*k)*84
        d['per-point weights + 3 dots, later (15+31.5k)']=(15+31.5*k)*Q
    return sum(d.values())
R=lambda name:F[name][1]
def stir_ram(k):
    L,Q,N,lev,h,p=counts(k)
    # per-unit RAM rows from the fused k=4 profile; leaf reads scale with k
    r = (R('accept_out')/84*84 + R('accept')/(L4-84)*(L-84)
        + R('unique_loop_plain')/84*L + 3*(k*84+3*k*Q)            # steps: 3 rows each
        + (R('plain_leaf')/84)*84 + (R('quotiented_leaf')/Q4)*Q + (R('tv_loop')+R('tq_loop'))/Q4*Q
        + R('inverse_sum_loop')/Q4*Q + R('node_loop')/L4*L
        + (R('merkle_leaf_loop')/L4 - 12 + 3*k)*L
        + R('dot4_loop')/(2*N4+2*p4['deg1']+L4)*(2*N+2*p['deg1']+L)
        + R('powers_loop')/112*max(max(p['n']),p['deg1']) + R('absorb_loop')/h4*h)
    known4 = sum(R(x) for x in ['accept_out','accept','unique_loop_plain','unique_loop_quotiented','plain_leaf','quotiented_leaf','tv_loop','tq_loop','inverse_sum_loop','node_loop','merkle_leaf_loop','dot4_loop','powers_loop','absorb_loop','x_fold_step_0','x_fold_step_1'])
    rest = 30885 - known4
    return r + rest*len(p['t'])/4
def fri2(k,fused):
    f=FR[k]; qr=84*f['r']
    hashing = 0 if k==2 else 22+{4:0,8:1,16:4}[k]
    fold_old=10+14*k; fold_new=32+2*math.log2(k)+k+6
    fold=min(fold_old,fold_new) if fused else fold_old
    final=(40-23.4+1+5/16) if fused else 40
    return qr*(22+hashing)+qr*fold+2*f['lev']+final*f['fin']+(40 if fused else 0)+5200+5500+1125*f['r']
for k in (2,4,8,16): print(f"FRI {k}: none {fri2(k,False):8,.0f}  fused {fri2(k,True):8,.0f}")
for k in (4,8,16): print(f"STIR {k}: none {stir(k,False):8,.0f}  fused {stir(k,True):8,.0f}  RAM fused {stir_ram(k):8,.0f}")
