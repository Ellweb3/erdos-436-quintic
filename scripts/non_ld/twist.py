"""Twist sets of the LD(p,s) families (docs/ld_families.md).
ell(x) = unit part of x (x * p^{-v_p(x)}) mod p^s, a unit of Z/p^s.
calT(p,s): the set of triples (ell(x),ell(x+1),ell(x+2)) occurring with positive Haar probability,
  with their probabilities.  Computed two ways:
  (i) closed form (case analysis, docs s.1), (ii) brute force over x mod p^(2s+2).
T(C) = { C(u a) - 2 C(u b) + C(u c) : (a,b,c) in calT, u unit }  (values in Z/N, C : U -> Z/N).
usage: python3 twist.py      (self-test)"""
from fractions import Fraction as Fr
from math import gcd
import random, itertools, sys

def units(p,s): q=p**s; return [x for x in range(q) if x%p]
def vp(x,p):
    v=0
    while x%p==0: x//=p; v+=1
    return v,x

def calT_closed(p,s):
    """exact law of the triple, closed form. p odd."""
    q=p**s; U=units(p,s); P={}
    def add(t,pr): P[t]=P.get(t,0)+pr
    # type A: x mod p not in {0,-1,-2}; x mod p^s = t uniform among such residues
    for t in range(q):
        if t%p and (t+1)%p and (t+2)%p: add((t,(t+1)%q,(t+2)%q), Fr(1,q))
    # type B_j: x+j = p^v y, y unit; prob of v and y mod p^s: p^-v (1-1/p) / phi(p^s) ... = p^-v / q * ... 
    # P(v_p(x+j)=v, y = y0 mod p^s) = p^{-v} * (1/p^s)   (y0 a unit, any of phi(q) values)
    for j in range(3):
        for v in range(1,s+1):          # v >= s all give the same triple; lump v>=s
            pv = Fr(1,p**v)/q if v<s else Fr(1,p**v)/q*Fr(p,p-1)   # sum_{v'>=s} p^{-v'} = p^{-s} p/(p-1)
            for y in U:
                tr=[None]*3
                for i in range(3):
                    tr[i] = y if i==j else ((i-j)+p**v*y)%q
                add(tuple(tr),pv)
    return P

def calT_brute(p,s):
    """law of the triple from x mod p^M, M=2s+2; residues where some valuation >= M-s are
       resolved by noting v>=s already fixes the triple except the free y: we just skip them
       and check the total mass of the skipped part is tiny; return support + masses."""
    q=p**s; M=2*s+2; Q=p**M; P={}; skipped=0
    for x in range(Q):
        tr=[]; ok=True
        for i in range(3):
            z=(x+i)%Q
            if z==0: ok=False; break
            v,y=vp(z,p)
            if v> M-s: ok=False; break     # y known only mod p^{M-v} < p^s
            tr.append(y%q)
        if ok: P[tuple(tr)]=P.get(tuple(tr),0)+Fr(1,Q)
        else: skipped+=1
    return P, Fr(skipped,Q)

def twistset(p,s,C,N):
    """C: dict unit->Z/N.  returns dict Delta -> probability (over x and u)."""
    q=p**s; U=units(p,s); out={}
    for (a,b,c),pr in calT_closed(p,s).items():
        for u in U:
            d=(C[u*a%q]-2*C[u*b%q]+C[u*c%q])%N
            out[d]=out.get(d,0)+pr/len(U)
    return out

if __name__=='__main__':
    for p,s in [(3,1),(3,2),(5,1),(5,2),(7,1),(7,2),(11,1),(3,3)]:
        Pc=calT_closed(p,s); Pb,sk=calT_brute(p,s)
        assert abs(sum(Pc.values())-1)==0, (p,s,sum(Pc.values()))
        # support must agree; masses agree up to the skipped mass
        assert set(Pb)<=set(Pc), (p,s,set(Pb)-set(Pc))
        assert set(Pb)==set(Pc), (p,s,set(Pc)-set(Pb))
        err=max(abs(Pc[t]-Pb.get(t,0)) for t in Pc)
        print(f"p={p} s={s}: |calT|={len(Pc)} brute support equal; max mass diff {float(err):.2e} <= skipped {float(sk):.2e}")
        assert err<=sk
    # Theorem 1: {delta_u, 2 delta_u} subset T for every C, every u; check random C
    random.seed(1)
    for p,s in [(3,1),(3,2),(5,1),(5,2),(7,1),(7,2),(11,1),(13,1)]:
        q=p**s; U=units(p,s)
        for trial in range(200):
            N=random.choice([30,60,97,120,1000003])
            C={u:random.randrange(N) for u in U}
            T=twistset(p,s,C,N)
            for u in U:
                d=(C[2*u%q]-C[u])%N
                assert d in T and (2*d)%N in T
                e=(C[(-u)%q]-C[u])%N
                assert e in T and (-e)%N in T
    print("Theorem 1 check: {d_u,2d_u} and {+-e_u} in T for all random C: OK")
    # symmetry of T and whether some d has {+-d,+-2d} in T
    for p,s in [(5,1),(7,1),(5,2),(11,1)]:
        q=p**s; U=units(p,s); N=1000003; sym=0; four=0; tr=300
        for _ in range(tr):
            C={u:random.randrange(N) for u in U}; T=set(twistset(p,s,C,N))
            if all((-t)%N in T for t in T): sym+=1
            if any(all(x%N in T for x in (d,-d,2*d,-2*d)) for d in T): four+=1
        print(f"p={p} s={s} generic C (N=1000003): T=-T in {sym}/{tr}; some d with all of +-d,+-2d in T: {four}/{tr}; |T| typical {len(T)}")
