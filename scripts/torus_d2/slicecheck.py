#!/usr/bin/env python3
"""Numerical sanity check of the slicing step of Theorem D (torus_d2.md).
For a maximal admissible cell set A (slack, T={d,2d}) on Z/N1 x Z/N2 with d = (dx/N1, dy/N2) = u/n,
write u = g v (v primitive) and t = g/n. For random z, the slice S_z = {s in [0,1): z + s v in E_A}
is a finite union of intervals; check exactly (rational arithmetic) that no three open intervals
I, J, K of S_z have t or 2t in I + K - 2J (mod 1). Theorem D says this must always hold."""
import sys, random, math
from fractions import Fraction as F
import importlib.util, os
spec = importlib.util.spec_from_file_location("gs", os.path.join(os.path.dirname(os.path.abspath(__file__)), "gridsat_lib.py"))
gs = importlib.util.module_from_spec(spec); spec.loader.exec_module(gs)
from pysat.solvers import Cadical153
from pysat.card import CardEnc, EncType
from pysat.formula import IDPool

def maxset(N1, N2, R):
    n = N1*N2; best = None; k = 1
    while True:
        s = Cadical153(); pool = IDPool(start_from=n+1)
        for t in gs.triples(N1, N2, R): s.add_clause([-(i+1) for i in t])
        s.add_clause([1])
        for c in CardEnc.atleast(list(range(1, n+1)), bound=k, vpool=pool, encoding=EncType.seqcounter).clauses: s.add_clause(c)
        if not s.solve(): return best
        best = [i for i in range(n) if s.get_model()[i] > 0]; k = len(best)+1

def slice_intervals(A, N1, N2, z, v):
    # breakpoints in s where a coordinate crosses a grid line
    bps = {F(0), F(1)}
    for (zi, vi, Ni) in ((z[0], v[0], N1), (z[1], v[1], N2)):
        if vi == 0: continue
        for m in range(-abs(vi)*Ni-2*Ni, 2*abs(vi)*Ni+2*Ni):
            s = (F(m, Ni) - zi) / vi
            if 0 < s < 1: bps.add(s)
    bps = sorted(bps); ivs = []
    for a, b in zip(bps, bps[1:]):
        mid = (a+b)/2
        x = (z[0] + mid*v[0]) % 1; y = (z[1] + mid*v[1]) % 1
        if (math.floor(x*N1) % N1)*N2 + (math.floor(y*N2) % N2) in A:
            if ivs and ivs[-1][1] == a: ivs[-1] = (ivs[-1][0], b)
            else: ivs.append((a, b))
    return ivs

def admissible1d(ivs, t):
    for (a1, b1) in ivs:
        for (a2, b2) in ivs:
            for (a3, b3) in ivs:
                lo, hi = a1 + a3 - 2*b2, b1 + b3 - 2*a2   # open interval I+K-2J
                for tau in (t, 2*t):
                    # is tau + integer in (lo, hi)?
                    m = math.floor(lo - tau) + 1
                    if tau + m < hi: return False
    return True

if __name__ == '__main__':
    random.seed(1); bad = 0; tot = 0
    for (N1, N2, dx, dy) in [(12,12,6,2),(12,12,6,4),(12,12,4,6),(12,12,6,1),(10,10,5,2),(8,12,4,2),(12,12,0,2),(12,12,3,4),(12,18,6,3),(12,18,4,9)]:
        R = gs.forbidden(N1, N2, gs.twists(dx, dy, N1, N2, False), True)
        A = maxset(N1, N2, R)
        if not A: print(f"{N1}x{N2} d=({dx},{dy}): alpha=0"); continue
        n = math.lcm(N1, N2); u = (dx*n//N1, dy*n//N2); g = math.gcd(math.gcd(*u), n)
        v = (u[0]//g, u[1]//g); t = F(g, n)
        # v must be primitive as an integer vector: divide out gcd(v) and adjust t
        gv = math.gcd(*v); v = (v[0]//gv, v[1]//gv); t = (t*gv) % 1
        Aset = set(A); worst = 0; ok = True
        for _ in range(200):
            z = (F(random.randrange(10**6), 10**6), F(random.randrange(10**6), 10**6))
            ivs = slice_intervals(Aset, N1, N2, z, v)
            meas = sum(b-a for a, b in ivs); worst = max(worst, meas)
            tot += 1
            if not admissible1d(ivs, t): ok = False; bad += 1
        print(f"{N1}x{N2} d=({dx},{dy}) |A|={len(A)} dens={len(A)/(N1*N2):.4f} line v={v} t={t}: 200 slices, all 1-D admissible={ok}, max slice measure={float(worst):.4f}", flush=True)
    print(f"TOTAL slices {tot}, non-admissible {bad}")
