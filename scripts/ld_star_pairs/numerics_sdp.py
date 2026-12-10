r"""Level-3 local LP + Lasserre-type localizing PSD constraints, plain Z/N model, single LD*(3,1) pair.

As numerics_lp.py ('zn' mode, all triples, symmetrised f = r_AA = r_BB, g = r_AB = r_BA, alpha = beta), plus for
each colour X in {A, B, O} the localizing moment matrix
    L_X = [[ m(X),        r_XY(t)              ],
           [ r_XY(s),     P_{s,t}(X Y Z)        ]]   indexed by (s, Y), (t, Z), s, t in Z/N, Y, Z in {A, B}
which is E_u[1_X(u) v v^T] with v = (1, 1_Y(u+s))_{s,Y}, hence PSD for every genuine pair.
Feasibility for fixed alpha (Clarabel), bisection over alpha.  NUMERICAL only.
usage: python numerics_sdp.py N ... [--iters 12]
"""
import argparse, itertools
import numpy as np
import cvxpy as cp

W3 = list(itertools.product(range(3), repeat=3))
FORB = {w for w in itertools.product(range(2), repeat=3) if len(set(w)) > 1}


def feasible(N, alpha, psd=True):
    f = cp.Variable(N); g = cp.Variable(N)
    P = {w: cp.Variable((N, N), nonneg=True) for w in W3}
    cons = [f >= 0, g >= 0, f[0] == alpha, g[0] == 0]
    for s in range(1, N):
        cons += [f[s] == f[N - s], g[s] == g[N - s]]
    S = np.arange(N)
    idx = lambda sh: (sh % N)

    def r(X, Y, sh):  # sh: integer array (N,N) of shifts -> expression (N,N)
        F = f[idx(sh).ravel()]; G = g[idx(sh).ravel()]
        if X == 2 and Y == 2: e = 2 * F + 2 * G + (1 - 4 * alpha)
        elif X == 2 or Y == 2: e = alpha - F - G
        else: e = F if X == Y else G
        return cp.reshape(e, (N, N), order='C')

    s_ = np.repeat(S[:, None], N, 1); t_ = np.repeat(S[None, :], N, 0)
    for X in range(3):
        for Y in range(3):
            cons.append(sum(P[w] for w in W3 if w[0] == X and w[1] == Y) == r(X, Y, s_))
            cons.append(sum(P[w] for w in W3 if w[0] == X and w[2] == Y) == r(X, Y, t_))
            cons.append(sum(P[w] for w in W3 if w[1] == X and w[2] == Y) == r(X, Y, t_ - s_))
    # forbidden
    for s in range(N):
        for t in range(N):
            mids = []
            if (2 * s - t) % N == 0: mids.append((0, 1, 2))
            if (s + t) % N == 0: mids.append((1, 0, 2))
            if (2 * t - s) % N == 0: mids.append((0, 2, 1))
            for (e1, m, e2) in mids:
                for w in W3:
                    if (w[e1], w[m], w[e2]) in FORB:
                        cons.append(P[w][s, t] == 0)
    # Fourier positivity, Z/N: fhat(0) = ghat(0) = alpha^2, fhat +- ghat >= 0
    C = np.cos(2 * np.pi * np.outer(S, S) / N) / N
    cons += [C @ f + C @ g >= 0, C @ f - C @ g >= 0, C[0] @ f == alpha ** 2, C[0] @ g == alpha ** 2]
    if psd:
        for X in range(3):
            mX = alpha if X < 2 else 1 - 2 * alpha
            top = cp.hstack([cp.reshape(r(X, Y, t_)[0, :], (1, N), order='C') for Y in range(2)])
            blocks = [[P[(X, Y, Z)] for Z in range(2)] for Y in range(2)]
            L = cp.bmat([[cp.reshape(mX, (1, 1), order='C'), top],
                         [top.T, cp.bmat(blocks)]])
            Lv = cp.Variable((2 * N + 1, 2 * N + 1), PSD=True)
            cons.append(Lv == L)
    pr = cp.Problem(cp.Minimize(0), cons)
    pr.solve(solver=cp.CLARABEL)
    global LAST
    LAST = (f.value, g.value)
    return pr.status in ('optimal', 'optimal_inaccurate')


if __name__ == '__main__':
    ap = argparse.ArgumentParser()
    ap.add_argument('N', type=int, nargs='+')
    ap.add_argument('--iters', type=int, default=12)
    ap.add_argument('--nopsd', action='store_true')
    ap.add_argument('--kmin', type=float, default=0.0, help='scan k from kmin*N')
    ap.add_argument('--kmax', type=float, default=0.5)
    a = ap.parse_args()
    for N in a.N:
        # the feasible set in alpha need not be an interval (|A| = N alpha is an integer for genuine sets
        # and the PSD constraints partly see this), so scan alpha = k/N
        ks = range(max(1, int(a.kmin * N)), int(a.kmax * N) + 1)
        feas = [k for k in ks if feasible(N, k / N, not a.nopsd)]
        print(f"N={N} psd={not a.nopsd} scanned k={ks.start}..{ks.stop-1}: feasible k (alpha = k/N): {feas}; max ratio {max(feas)/N if feas else 0:.4f}",
              flush=True)
