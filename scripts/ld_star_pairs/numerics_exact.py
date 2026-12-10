"""Exact optima for single LD*(3,1) colour pairs (A, B) in Z/N (docs/ld_star_pairs/route_numerics.md).

Forbidden: x + w - 2y in S (mod N) with (x, y, w) of a non-constant word in {A,B}^3, i.e.
  (A,A,B),(B,A,A),(A,B,B),(B,B,A),(A,B,A),(B,A,B)   [endpoint, midpoint, endpoint].
Models:
  slack : S = {-1,0,1}  (cells of side 1/N on T, exact criterion => every solution is a genuine pair on T;
          Theorem B of problem_b.md => sup over N of value/N equals the sup on T)
  pure  : S = {0}       (plain Z/N; for N = 0 mod 3 the coset pair 1+3Z, 2+3Z has density 1/3 each)
Objectives:
  sum   : max |A|+|B|   (trivially N: B empty)
  sum1  : max |A|+|B| with |A|, |B| >= 1
  min   : max min(|A|,|B|)
  front : for every a, max |B| subject to |A| >= a   (Pareto frontier)
Solver: OR-tools CP-SAT, 4 workers; optimality is proved by the solver (status OPTIMAL); every witness is
re-checked by direct enumeration.
usage: python numerics_exact.py MODEL OBJ N1 N2 ... [--tl SEC]
"""
import sys, argparse, itertools
from ortools.sat.python import cp_model

WORDS = [w for w in itertools.product((0, 1), repeat=3) if len(set(w)) > 1]


def build(N, S):
    m = cp_model.CpModel()
    X = [[m.NewBoolVar(f"{'AB'[c]}{i}") for i in range(N)] for c in (0, 1)]
    for i in range(N):
        for j in range(N):
            for s in S:
                k = (2 * j - i + s) % N
                if k < i:
                    continue  # (i,j,k) and (k,j,i) give mirror clauses; words are closed under reversal
                for w in WORDS:
                    m.AddBoolOr([X[w[0]][i].Not(), X[w[1]][j].Not(), X[w[2]][k].Not()])
    return m, X


def check(N, S, A, B):
    col = {}
    for x in A:
        col.setdefault(x, set()).add(0)
    for x in B:
        col.setdefault(x, set()).add(1)
    for i in range(N):
        for j in range(N):
            for s in S:
                k = (2 * j - i + s) % N
                for w in WORDS:
                    if w[0] in col.get(i, ()) and w[1] in col.get(j, ()) and w[2] in col.get(k, ()):
                        return False
    return True


def solve(N, S, obj, lowA=None, tl=600):
    m, X = build(N, S)
    a, b = sum(X[0]), sum(X[1])
    m.Add(X[0][0] == 1) if obj != 'front' else None  # translation: wlog 0 in A (A nonempty at optimum)
    if obj in ('sum', 'sum1'):
        m.Add(a >= b)  # A <-> B symmetry
        if obj == 'sum1':
            m.Add(b >= 1)  # both non-empty
        m.Maximize(a + b)
    elif obj == 'min':
        t = m.NewIntVar(0, N, 't')
        m.Add(t <= a); m.Add(t <= b); m.Add(a >= b)
        m.Maximize(t)
    else:
        m.Add(a >= lowA)
        m.Maximize(b)
    sv = cp_model.CpSolver()
    sv.parameters.num_workers = 4
    sv.parameters.max_time_in_seconds = tl
    st = sv.Solve(m)
    if st not in (cp_model.OPTIMAL, cp_model.FEASIBLE):
        return sv.StatusName(st), None, None, None
    A = [i for i in range(N) if sv.Value(X[0][i])]
    B = [i for i in range(N) if sv.Value(X[1][i])]
    assert check(N, S, A, B), "witness failed re-check"
    return sv.StatusName(st), int(sv.ObjectiveValue()), A, B


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('model', choices=['slack', 'pure'])
    ap.add_argument('obj', choices=['sum', 'sum1', 'min', 'front'])
    ap.add_argument('N', type=int, nargs='+')
    ap.add_argument('--tl', type=float, default=600)
    A_ = ap.parse_args()
    S = (-1, 0, 1) if A_.model == 'slack' else (0,)
    for N in A_.N:
        if A_.obj == 'front':
            for a in range(1, N):
                st, v, A, B = solve(N, S, 'front', lowA=a, tl=A_.tl)
                if v is None:
                    print(f"N={N} |A|>={a}: {st}", flush=True); break
                print(f"N={N} |A|>={a}: max|B|={v} ({st}) |A|={len(A)} A={A} B={B}", flush=True)
                if v == 0:
                    break
        else:
            st, v, A, B = solve(N, S, A_.obj, tl=A_.tl)
            print(f"{A_.model} {A_.obj} N={N}: {v} ({st}) ratio={v/N if v is not None else None:.4f} "
                  f"|A|={len(A)} |B|={len(B)} A={A} B={B}", flush=True)
