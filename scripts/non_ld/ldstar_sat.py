"""SAT search for run-free LD*(p,s) processes (docs/non_ld.md, section 5).

LD*(p,s):  X_n = c_{u l(a+n)}(theta + n alpha) + U,  one balanced k-colouring c_w of the torus per unit
w of Z/p^s.  Run-free  <=>  for every unit-part triple (a,b,c) of calT(p,s) (twist.py) and every unit u,
no colour j has x in c_{ua}^{-1}(j), y in c_{ub}^{-1}(j), w in c_{uc}^{-1}(j) with x + w = 2y
(points theta, theta+s, theta+2s).  Colourings by cells of Z/N1 x Z/N2 with the exact slack criterion
(i + k - 2j in {-1,0,1}^D), so every SAT witness is a genuine measurable colouring.

modes:  ld*   : the full LD*(p,s) constraint set (all of calT(p,s), all u)
        pairs : only the patterns given by --pats, e.g. --pats 112,212 for P2 (asymmetric pair problem)
usage:  python ldstar_sat.py p s N1 [N2] [--k 5] [--pats 112,212] [--tl SECONDS]
"""
import sys, itertools, time, argparse
from pysat.formula import CNF, IDPool
from pysat.card import CardEnc, EncType
from pysat.solvers import Cadical153
from twist import calT_closed, units

ap = argparse.ArgumentParser()
ap.add_argument('p', type=int); ap.add_argument('s', type=int); ap.add_argument('N1', type=int)
ap.add_argument('N2', type=int, nargs='?', default=1)
ap.add_argument('--k', type=int, default=5)
ap.add_argument('--pats', default=None)
ap.add_argument('--noslack', action='store_true')
ap.add_argument('--m', type=int, default=1, help='valuation classes: colourings c_(w, v_p mod m) (LD*(p,s,m))')
A = ap.parse_args()
p, s, N1, N2, K = A.p, A.s, A.N1, A.N2, A.k
q = p**s
cells = [(i, j) for i in range(N1) for j in range(N2)]
NC = len(cells); assert NC % K == 0
idx = {c: t for t, c in enumerate(cells)}
if A.pats:
    # patterns over two colourings labelled 1,2 (positions: endpoint, midpoint, endpoint)
    W = [1, 2]
    trip = set(tuple(int(ch) for ch in t) for t in A.pats.split(','))
elif A.m == 1:
    W = units(p, s)
    trip = set()
    for (a, b, c) in calT_closed(p, s):
        for u in W:
            trip.add((u*a % q, u*b % q, u*c % q))
else:
    # LD*(p,s,m): index (unit part mod p^s, (v_p + rho) mod m), rho uniform; see docs/non_ld.md s.5
    m = A.m; U = units(p, s)
    W = [(w, r) for w in U for r in range(m)]
    trip = set()
    for u in U:
        for rho in range(m):
            for t in range(q):                       # type A: three units, valuation 0
                if t % p and (t+1) % p and (t+2) % p:
                    trip.add(tuple((u*x % q, rho) for x in (t, t+1, t+2)))
            for j in range(3):                       # type B_j: x+j = p^v y
                for y in U:
                    for v in list(range(1, s)) + ['deep']:
                        vs = range(m) if v == 'deep' else [v % m]
                        for vr in vs:
                            tr = []
                            for i in range(3):
                                if i == j:
                                    tr.append((u*y % q, (rho+vr) % m))
                                else:
                                    pv = 0 if v == 'deep' else p**v
                                    tr.append((u*((i-j) + pv*y) % q, rho))
                            trip.add(tuple(tr))
pool = IDPool()
X = lambda w, t, j: pool.id(('x', w, t, j))
cnf = CNF()
for w in W:
    for t in range(NC):
        cnf.append([X(w, t, j) for j in range(K)])
        for j1 in range(K):
            for j2 in range(j1+1, K):
                cnf.append([-X(w, t, j1), -X(w, t, j2)])
    for j in range(K):
        e = CardEnc.equals(lits=[X(w, t, j) for t in range(NC)], bound=NC//K, vpool=pool, encoding=EncType.seqcounter)
        cnf.extend(e.clauses)
# symmetry: colour of cell 0 in the first colouring is 0
cnf.append([X(W[0], 0, 0)])
sl = [0] if A.noslack else [-1, 0, 1]
offs = list(itertools.product(sl, repeat=2)) if N2 > 1 else [(e, 0) for e in sl]
ntr = 0
for (w1, w2, w3) in trip:
    for (i1, i2) in cells:
        for (j1, j2) in cells:
            for (e1, e2) in offs:
                k = ((2*j1 - i1 + e1) % N1, (2*j2 - i2 + e2) % N2)
                a, b, c = idx[(i1, i2)], idx[(j1, j2)], idx[k]
                for j in range(K):
                    cnf.append([-X(w1, a, j), -X(w2, b, j), -X(w3, c, j)])
                ntr += 1
t0 = time.time()
with Cadical153(bootstrap_with=cnf.clauses) as S:
    r = S.solve()
    dt = time.time() - t0
    print(f"p={p} s={s} m={A.m} grid={N1}x{N2} k={K} |W|={len(W)} patterns={len(trip)} -> {'SAT' if r else 'UNSAT'}  ({len(cnf.clauses)} clauses, {dt:.1f}s)", flush=True)
    if r:
        m = set(l for l in S.get_model() if l > 0)
        col = {w: [next(j for j in range(K) if X(w, t, j) in m) for t in range(NC)] for w in W}
        for w in W:
            print(f"  c_{w}: " + ''.join(map(str, col[w])))
        # independent re-check of the witness
        bad = 0
        for (w1, w2, w3) in trip:
            for (i1, i2) in cells:
                for (j1, j2) in cells:
                    for (e1, e2) in offs:
                        k = ((2*j1 - i1 + e1) % N1, (2*j2 - i2 + e2) % N2)
                        if col[w1][idx[(i1, i2)]] == col[w2][idx[(j1, j2)]] == col[w3][idx[k]]:
                            bad += 1
        bal = all(col[w].count(j) == NC//K for w in W for j in range(K))
        print(f"  recheck: violations={bad} balanced={bal}")
