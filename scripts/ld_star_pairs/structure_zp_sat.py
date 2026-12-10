"""Exact (no-slack) Z/N analogue of LD*(3,1) (docs/ld_star_pairs/route_structure.md).
Colouring of Z/N x {1,2} by k colours, colour j = (A_j, B_j); forbidden: x + w = 2y (mod N) with
(x, y, w) in fibres given by a non-constant word of {1,2}^3, all of colour j.
modes:  full  : k colours, |A_j|, |B_j| in {floor(N/k), ceil(N/k)}   -> SAT/UNSAT
        single: one colour, max min(|A|,|B|) (binary search on cardinality)
usage: python structure_zp_sat.py full N [--k 5]   |   python structure_zp_sat.py single N
"""
import sys, argparse, itertools
from pysat.formula import IDPool
from pysat.card import CardEnc, EncType
from pysat.solvers import Cadical153

WORDS = [w for w in itertools.product((1, 2), repeat=3) if len(set(w)) > 1]

def forbid(N, var, j, clauses):
    seen = set()
    for x in range(N):
        for y in range(N):
            w = (2*y - x) % N
            for e in WORDS:
                t = ((x, e[0]), (y, e[1]), (w, e[2]))
                key = (frozenset([t[0], t[2]]), t[1])
                if key in seen: continue
                seen.add(key)
                clauses.append([-var(j, *t[0][::-1]), -var(j, *t[1][::-1]), -var(j, *t[2][::-1])])

def check(N, k, col):  # col[f][x] colour of x in fibre f
    for x in range(N):
        for y in range(N):
            w = (2*y - x) % N
            for e in WORDS:
                if col[e[0]][x] == col[e[1]][y] == col[e[2]][w]: return False
    return True

def run_full(N, k):
    pool = IDPool(); var = lambda j, f, x: pool.id((j, f, x))
    cl = []
    for f in (1, 2):
        for x in range(N):
            lits = [var(j, f, x) for j in range(k)]
            cl.append(lits)
            cl += CardEnc.atmost(lits, 1, vpool=pool, encoding=EncType.pairwise).clauses
    lo, hi = N // k, -(-N // k)
    for j in range(k):
        for f in (1, 2):
            lits = [var(j, f, x) for x in range(N)]
            cl += CardEnc.atleast(lits, lo, vpool=pool, encoding=EncType.seqcounter).clauses
            cl += CardEnc.atmost(lits, hi, vpool=pool, encoding=EncType.seqcounter).clauses
        forbid(N, var, j, cl)
    cl.append([var(0, 1, 0)])  # symmetry: colour of 0 in fibre 1 is 0
    s = Cadical153(bootstrap_with=cl)
    if not s.solve(): return None
    m = set(l for l in s.get_model() if l > 0)
    col = {f: [next(j for j in range(k) if var(j, f, x) in m) for x in range(N)] for f in (1, 2)}
    assert check(N, k, col)
    return col

def single_ok(N, kk):
    pool = IDPool(); var = lambda j, f, x: pool.id((f, x))
    cl = []
    forbid(N, var, 0, cl)
    for f in (1, 2):
        lits = [var(0, f, x) for x in range(N)]
        cl += CardEnc.atleast(lits, kk, vpool=pool, encoding=EncType.seqcounter).clauses
    cl.append([var(0, 1, 0)])
    s = Cadical153(bootstrap_with=cl)
    if not s.solve(): return None
    m = set(l for l in s.get_model() if l > 0)
    return [x for x in range(N) if var(0, 1, x) in m], [x for x in range(N) if var(0, 2, x) in m]

if __name__ == '__main__':
    ap = argparse.ArgumentParser(); ap.add_argument('mode'); ap.add_argument('N', type=int)
    ap.add_argument('--k', type=int, default=5); a = ap.parse_args()
    if a.mode == 'full':
        col = run_full(a.N, a.k)
        print(a.N, a.k, 'UNSAT' if col is None else 'SAT', '' if col is None else col, flush=True)
    else:
        best, wit = 0, None
        kk = 1
        while True:
            r = single_ok(a.N, kk)
            if r is None: break
            best, wit = kk, r; kk += 1
        print(a.N, 'maxmin', best, 'ratio %.4f' % (best / a.N), wit, flush=True)
