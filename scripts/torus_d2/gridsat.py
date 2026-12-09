#!/usr/bin/env python3
"""SAT models for Problem B_2 on Z/N1 x Z/N2 cells (twists {d,2d}, optionally {±d,±2d}).

A cell set A is admissible at grid shift delta iff there are no a,b,c in A (repetition allowed)
with a - 2b + c in tau + S for tau in T, where S = {-1,0,1}^2 (slack, = measurable criterion,
problem_b.md Thm B) or S = {0} (exact finite-group version, NOT a statement about measurable sets).

usage:
  gridsat.py single N1 N2 [--noslack] [--four] [--k K] [--d dx dy] [--timeout s]
      for every delta in the quarter 0<=dx<=N1/2, 0<=dy<=N2/2 (or the given one):
      exact alpha by SAT (k = floor(cells/6) first, then upward / downward).
  gridsat.py colour N1 N2 [--noslack] [--four] [--d dx dy] [--timeout s]
      balanced 5-colouring (each class exactly cells/5) with every class admissible.
"""
import sys, time, itertools, argparse
from pysat.solvers import Cadical153
from pysat.card import CardEnc, EncType
from pysat.formula import IDPool

def forbidden(N1, N2, T, slack):
    S = [(ex, ey) for ex in (-1, 0, 1) for ey in (-1, 0, 1)] if slack else [(0, 0)]
    R = {((tx+ex) % N1, (ty+ey) % N2) for (tx, ty) in T for (ex, ey) in S}
    return R

def triples(N1, N2, R):
    """set of frozensets {a,b,c} (cell indices) with a-2b+c in R; returns (units, clauses)."""
    n = N1*N2
    out = set()
    for a in range(n):
        a1, a2 = divmod(a, N2)
        for b in range(n):
            b1, b2 = divmod(b, N2)
            for (r1, r2) in R:
                c1 = (r1 + 2*b1 - a1) % N1; c2 = (r2 + 2*b2 - a2) % N2
                out.add(frozenset((a, b, c1*N2+c2)))
    return out

def twists(dx, dy, N1, N2, four):
    T = [(dx % N1, dy % N2), ((2*dx) % N1, (2*dy) % N2)]
    if four:
        T += [((-dx) % N1, (-dy) % N2), ((-2*dx) % N1, (-2*dy) % N2)]
    return T

def solve_single(N1, N2, R, k, timeout=None):
    n = N1*N2
    tr = triples(N1, N2, R)
    if any(len(t) == 1 and 0 in t for t in tr):  # cell 0 alone forbidden => everything
        return False, None
    pool = IDPool(start_from=n+1)
    s = Cadical153()
    for t in tr:
        s.add_clause([-(i+1) for i in t])
    s.add_clause([1])  # translation invariance: cell 0 in A
    card = CardEnc.atleast(lits=list(range(1, n+1)), bound=k, vpool=pool, encoding=EncType.seqcounter)
    for c in card.clauses: s.add_clause(c)
    ok = s.solve()
    model = [i for i in range(n) if s.get_model()[i] > 0] if ok else None
    s.delete()
    return ok, model

def check_set(N1, N2, R, A):
    A = set(A)
    for a in A:
        for b in A:
            for (r1, r2) in R:
                c = (((r1 + 2*(b//N2) - a//N2) % N1)*N2 + (r2 + 2*(b % N2) - a % N2) % N2)
                if c in A: return False
    return True

def alpha(N1, N2, R):
    n = N1*N2
    k = max(1, n//6)
    ok, A = solve_single(N1, N2, R, k)
    if ok:
        best = A
        while True:
            ok2, A2 = solve_single(N1, N2, R, len(best)+1)
            if not ok2: break
            best = A2
        assert check_set(N1, N2, R, best)
        return len(best), best
    # go down
    while k > 1:
        k -= 1
        ok, A = solve_single(N1, N2, R, k)
        if ok:
            assert check_set(N1, N2, R, A); return len(A), A
    return 0, []

def solve_colour(N1, N2, R, timeout=None):
    n = N1*N2; assert n % 5 == 0
    var = lambda i, j: i*5 + j + 1
    pool = IDPool(start_from=5*n+1)
    s = Cadical153()
    tr = triples(N1, N2, R)
    for i in range(n):
        s.add_clause([var(i, j) for j in range(5)])
        for j in range(5):
            for j2 in range(j+1, 5): s.add_clause([-var(i, j), -var(i, j2)])
    for t in tr:
        for j in range(5): s.add_clause([-var(i, j) for i in t])
    for j in range(5):
        card = CardEnc.equals(lits=[var(i, j) for i in range(n)], bound=n//5, vpool=pool, encoding=EncType.seqcounter)
        for c in card.clauses: s.add_clause(c)
    s.add_clause([var(0, 0)])
    ok = s.solve()
    col = None
    if ok:
        m = s.get_model(); col = [next(j for j in range(5) if m[var(i, j)-1] > 0) for i in range(n)]
        for j in range(5):
            assert check_set(N1, N2, R, [i for i in range(n) if col[i] == j])
    s.delete()
    return ok, col

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('mode'); ap.add_argument('N1', type=int); ap.add_argument('N2', type=int)
    ap.add_argument('--noslack', action='store_true'); ap.add_argument('--four', action='store_true')
    ap.add_argument('--d', nargs=2, type=int)
    a = ap.parse_args()
    N1, N2 = a.N1, a.N2; n = N1*N2
    ds = [tuple(a.d)] if a.d else [(dx, dy) for dx in range(N1//2+1) for dy in range(N2//2+1) if (dx, dy) != (0, 0)]
    tag = f"N1={N1} N2={N2} cells={n} slack={'no' if a.noslack else 'yes'} twists={'4' if a.four else '2'}"
    best = (-1, None); t0 = time.time()
    for (dx, dy) in ds:
        R = forbidden(N1, N2, twists(dx, dy, N1, N2, a.four), not a.noslack)
        t1 = time.time()
        if a.mode == 'single':
            al, A = alpha(N1, N2, R)
            print(f"{tag} d=({dx},{dy}) alpha={al} ratio={al/n:.4f} t={time.time()-t1:.1f}s", flush=True)
            if al > best[0]: best = (al, (dx, dy), A)
        else:
            ok, col = solve_colour(N1, N2, R)
            print(f"{tag} d=({dx},{dy}) colour5={'SAT' if ok else 'UNSAT'} t={time.time()-t1:.1f}s", flush=True)
            if ok: print("  colouring rows:", [col[r*N2:(r+1)*N2] for r in range(N1)], flush=True)
    if a.mode == 'single':
        print(f"SUMMARY {tag} max alpha={best[0]} at d={best[1]} cells/6={n/6:.2f} cells/5={n/5:.2f} witness={sorted(best[2])} total={time.time()-t0:.1f}s")
main()
