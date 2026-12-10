"""All optimal pairs for max min(|A|,|B|) in the slack-cell model, up to translation / reflection / A<->B.

For each N: k = optimum (from numerics_exact.solve), then enumerate all (A, B) with |A| = |B| = k, 0 in A
(CP-SAT enumerate_all_solutions), canonicalise under the dihedral group of Z/N and the swap, and classify:
  'translate'  : B = A + t for some t (an LD(3,1)-type / Problem B instance)
  'pullback-m' : A, B invariant under x -> x + N/m (m > 1 maximal), i.e. pull-backs from Z/(N/m)
  'interval'   : A and B are cyclic intervals
usage: python numerics_extremal.py N ... [--k K] [--tl SEC]
"""
import argparse
from ortools.sat.python import cp_model
from numerics_exact import build, check, solve


class Coll(cp_model.CpSolverSolutionCallback):
    def __init__(s, X, N, cap):
        super().__init__(); s.X, s.N, s.sols, s.cap = X, N, [], cap

    def on_solution_callback(s):
        A = tuple(i for i in range(s.N) if s.Value(s.X[0][i]))
        B = tuple(i for i in range(s.N) if s.Value(s.X[1][i]))
        s.sols.append((A, B))
        if len(s.sols) >= s.cap:
            s.StopSearch()


def canon(N, A, B):
    best = None
    for (P, Q) in ((A, B), (B, A)):
        for sg in (1, -1):
            for t in range(N):
                a = tuple(sorted((sg * x + t) % N for x in P)); b = tuple(sorted((sg * x + t) % N for x in Q))
                if best is None or (a, b) < best:
                    best = (a, b)
    return best


def classify(N, A, B):
    tags = []
    sA, sB = set(A), set(B)
    for t in range(N):
        if {(x + t) % N for x in sA} == sB:
            tags.append(f'translate(t={t})'); break
    per = [m for m in range(2, N + 1) if N % m == 0 and all((x + N // m) % N in sA for x in sA)
           and all((x + N // m) % N in sB for x in sB)]
    if per:
        tags.append(f'periodic(N/{max(per)})')
    isint = lambda S: sum(1 for x in S if (x + 1) % N not in S) == 1
    if isint(sA) and isint(sB):
        tags.append('intervals')
    return ' '.join(tags) or 'other'


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('N', type=int, nargs='+')
    ap.add_argument('--k', type=int, default=None)
    ap.add_argument('--tl', type=float, default=300)
    ap.add_argument('--cap', type=int, default=200000)
    a = ap.parse_args()
    S = (-1, 0, 1)
    for N in a.N:
        k = a.k or solve(N, S, 'min', tl=a.tl)[1]
        m, X = build(N, S)
        m.Add(sum(X[0]) == k); m.Add(sum(X[1]) == k); m.Add(X[0][0] == 1)
        sv = cp_model.CpSolver(); sv.parameters.enumerate_all_solutions = True
        sv.parameters.num_workers = 1; sv.parameters.max_time_in_seconds = a.tl
        cb = Coll(X, N, a.cap); st = sv.Solve(m, cb)
        classes = {}
        for A, B in cb.sols:
            assert check(N, S, A, B)
            classes.setdefault(canon(N, A, B), 0)
        print(f"N={N} k={k} ({k/N:.4f}) raw={len(cb.sols)} status={sv.StatusName(st)} classes={len(classes)}", flush=True)
        for (A, B) in sorted(classes):
            print(f"   A={list(A)} B={list(B)}  [{classify(N, A, B)}]")
