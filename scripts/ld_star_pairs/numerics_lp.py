r"""Level-3 local-consistency LP + Fourier positivity for a single LD*(3,1) colour pair (A, B) on T.

Relaxation (docs/ld_star_pairs/route_numerics.md, section 3).  Fix a grid G = (1/N)Z/Z inside T.  For a measurable
pair (A, B) on T with A, B, O := T \ (A u B) and u uniform on T put
    r_XY(s)       = P(u in X, u+s in Y)                 (s in G)
    P_{s,t}(xyz)  = P(u in x, u+s in y, u+t in z)        (s, t in G; x, y, z in {A, B, O})
Constraints (all valid for every measurable pair on T, by continuity of these functions in s, t):
  * P_{s,t} is a probability vector; its three 2-point marginals are r(s), r(t), r(t-s);
  * P_{s,t}(xyz) = 0 when {x,y,z} c {A,B} is a non-constant word and the three points form x + w = 2y in G
    (t = 2s: midpoint u+s; s = -t: midpoint u; s = 2t: midpoint u+t);
  * r(0) = diag(alpha, beta, 1-alpha-beta);
  * matrix positivity of the Fourier series of R = [[r_AA, r_AB], [r_BA, r_BB]] restricted to the subgroup G:
    Rhat(k) >= 0 for k != 0 and Rhat(0) >= v v^T, v = (alpha, beta)      ['torus' mode]
    (in 'zn' mode, the plain Z/N problem: Rhat(0) = v v^T).
Symmetrisation (valid: the constraint set is convex and invariant under A<->B and x -> -x): r_AA = r_BB = f,
r_AB = r_BA = g, both even, alpha = beta.  Then matrix positivity is fhat(k) +- ghat(k) >= 0 and, at k = 0,
fhat(0) - ghat(0) >= 0, fhat(0) + ghat(0) >= 2 alpha^2 (torus) / = 2 alpha^2 and fhat(0) = ghat(0)... (zn: equalities).
For fixed alpha this is an LP; we report the largest alpha for which it is feasible (bisection).
Triples: 'ap' = only (0, s, 2s); 'all' = every (0, s, t).
usage: python numerics_lp.py N [--mode torus|zn] [--triples ap|all] [--nofourier]
"""
import sys, argparse, itertools
import numpy as np
import scipy.sparse as sp
from scipy.optimize import linprog

COL = 'ABO'
WORDS3 = list(itertools.product(range(3), repeat=3))
FORB = {w for w in itertools.product(range(2), repeat=3) if len(set(w)) > 1}


def build(N, alpha, mode, triples, fourier=True):
    # variables: f[0..N-1], g[0..N-1], then P blocks
    nv = 2 * N
    if triples == 'ap':
        trip = [(s, (2 * s) % N) for s in range(N)]
    else:
        trip = [(s, t) for s in range(N) for t in range(N)]
    off = {}
    for st in trip:
        off[st] = nv
        nv += 27
    rows, cols, vals, rhs = [], [], [], []
    eq = [0]

    def addeq(terms, b):
        for c, v in terms:
            rows.append(eq[0]); cols.append(c); vals.append(v)
        rhs.append(b); eq[0] += 1

    F = lambda s: s % N
    Gv = lambda s: N + (s % N)

    # r_XY(s) as affine expression: list of (col, coef), const
    def r(X, Y, s):
        s %= N
        a = alpha
        if X == 2 and Y == 2:  # r_OO = 1 - 2a - (r_AO + r_BO) ... = 1 - 4a + r_AA + r_AB + r_BA + r_BB
            return [(F(s), 2.0), (Gv(s), 2.0)], 1 - 4 * a
        if X == 2 or Y == 2:  # r_XO = a - r_XA - r_XB
            return [(F(s), -1.0), (Gv(s), -1.0)], a
        return ([(F(s), 1.0)] if X == Y else [(Gv(s), 1.0)]), 0.0

    # evenness / s = 0
    for s in range(N):
        if s < (-s) % N:
            addeq([(F(s), 1), (F(-s), -1)], 0); addeq([(Gv(s), 1), (Gv(-s), -1)], 0)
    addeq([(F(0), 1)], alpha); addeq([(Gv(0), 1)], 0)
    # triple marginals
    for (s, t), o in off.items():
        idx = {w: o + i for i, w in enumerate(WORDS3)}
        for X in range(3):
            for Y in range(3):
                for pos, shift in (((0, 1), s), ((0, 2), t), ((1, 2), t - s)):
                    terms = [(idx[w], 1.0) for w in WORDS3 if w[pos[0]] == X and w[pos[1]] == Y]
                    ex, c = r(X, Y, shift)
                    addeq(terms + [(cc, -v) for cc, v in ex], c)
        # forbidden words
        mids = []
        if (2 * s - t) % N == 0: mids.append((0, 1, 2))
        if (s + t) % N == 0: mids.append((1, 0, 2))
        if (2 * t - s) % N == 0: mids.append((0, 2, 1))
        for (e1, m, e2) in mids:
            for w in WORDS3:
                if (w[e1], w[m], w[e2]) in FORB:
                    addeq([(idx[w], 1.0)], 0)
    A_eq = sp.csr_matrix((vals, (rows, cols)), shape=(eq[0], nv))
    b_eq = np.array(rhs)
    # inequalities: Fourier positivity.  fhat(k) = (1/N) sum_s f(s) cos(2 pi k s / N)
    A_ub, b_ub = [], []
    if fourier:
        C = np.cos(2 * np.pi * np.outer(np.arange(N), np.arange(N)) / N) / N
        for k in range(N):
            for sg in (1, -1):
                row = np.zeros(nv); row[:N] = -C[k]; row[N:2 * N] = -sg * C[k]
                if k == 0 and sg == 1:
                    A_ub.append(row); b_ub.append(-2 * alpha ** 2)
                else:
                    A_ub.append(row); b_ub.append(0.0)
        if mode == 'zn':  # fhat(0) = ghat(0) = alpha^2
            row = np.zeros(nv); row[:N] = C[0]; A_eq = sp.vstack([A_eq, sp.csr_matrix(row)]); b_eq = np.append(b_eq, alpha ** 2)
            row = np.zeros(nv); row[N:2 * N] = C[0]; A_eq = sp.vstack([A_eq, sp.csr_matrix(row)]); b_eq = np.append(b_eq, alpha ** 2)
    A_ub = sp.csr_matrix(np.array(A_ub)) if A_ub else None
    b_ub = np.array(b_ub) if b_ub else None
    bounds = [(0, 1)] * nv
    return A_eq, b_eq, A_ub, b_ub, bounds, nv


def feasible(N, alpha, mode, triples, fourier):
    A_eq, b_eq, A_ub, b_ub, bounds, nv = build(N, alpha, mode, triples, fourier)
    res = linprog(np.zeros(nv), A_ub=A_ub, b_ub=b_ub, A_eq=A_eq, b_eq=b_eq, bounds=bounds, method='highs')
    return res.status == 0, res


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('N', type=int, nargs='+')
    ap.add_argument('--mode', default='torus', choices=['torus', 'zn'])
    ap.add_argument('--triples', default='ap', choices=['ap', 'all'])
    ap.add_argument('--nofourier', action='store_true')
    ap.add_argument('--iters', type=int, default=20)
    a = ap.parse_args()
    for N in a.N:
        lo, hi = 0.0, 0.5
        for _ in range(a.iters):
            mid = (lo + hi) / 2
            ok, _ = feasible(N, mid, a.mode, a.triples, not a.nofourier)
            lo, hi = (mid, hi) if ok else (lo, mid)
        print(f"N={N} mode={a.mode} triples={a.triples} fourier={not a.nofourier}: "
              f"max feasible alpha in [{lo:.6f}, {hi:.6f}]", flush=True)
