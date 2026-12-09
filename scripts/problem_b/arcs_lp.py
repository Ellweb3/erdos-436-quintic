# Single-set version of Problem B on T, for E = union of n arcs [a_i, a_i+L_i).
# For fixed positions a_i and shift d, the exact condition (+-d,+-2d in B_E) is a set of
# linear inequalities in the lengths L_i (see docs/problem_b.md, Lemma 2), so the best
# total length is an LP.  We maximise it by random restarts + hill climbing over (a,d).
# stdlib only.  usage: python3 arcs_lp.py n iters seed
import random, sys
from fractions import Fraction

def simplex_max(c, A, b):
    """maximise c.x s.t. A x <= b, x >= 0, with b >= 0 (origin feasible). Dense tableau, Bland."""
    m, n = len(A), len(c)
    T = [list(map(float, A[i])) + [1.0 if j == i else 0.0 for j in range(m)] + [float(b[i])] for i in range(m)]
    z = [-float(x) for x in c] + [0.0] * m + [0.0]
    basis = [n + i for i in range(m)]
    eps = 1e-12
    while True:
        piv = next((j for j in range(n + m) if z[j] < -eps), None)
        if piv is None: break
        best, r = None, None
        for i in range(m):
            if T[i][piv] > eps:
                q = T[i][-1] / T[i][piv]
                if best is None or q < best - 1e-15 or (abs(q - best) <= 1e-15 and basis[i] < basis[r]):
                    best, r = q, i
        if r is None: return float('inf'), None
        p = T[r][piv]; T[r] = [x / p for x in T[r]]
        for i in range(m):
            if i != r and abs(T[i][piv]) > eps:
                f = T[i][piv]; T[i] = [x - f * y for x, y in zip(T[i], T[r])]
        f = z[piv]; z = [x - f * y for x, y in zip(z, T[r])]
        basis[r] = piv
    x = [0.0] * n
    for i, bi in enumerate(basis):
        if bi < n: x[bi] = T[i][-1]
    return z[-1], x

def constraints(a, d):
    n = len(a); A = []; b = []
    def add(coef, rhs):
        A.append(coef); b.append(rhs)
    for i in range(n):
        for k in range(i + 1, n):          # arcs of E pairwise disjoint
            r = (a[k] - a[i]) % 1.0
            co = [0] * n; co[i] = 1; add(co, r)
            co = [0] * n; co[k] = 1; add(co, 1 - r)
    P = [d, -d, 2 * d, -2 * d]
    for i in range(n):
        for D in P:
            for k in range(n):
                for l in range(k, n):
                    # [2a_i+D, +2L_i) disjoint from (a_k+a_l, +L_k+L_l)
                    r = (a[k] + a[l] - 2 * a[i] - D) % 1.0
                    co = [0] * n; co[i] += 2; add(co, r)
                    co = [0] * n; co[k] += 1; co[l] += 1; add(co, 1 - r)
    return A, b

def value(a, d):
    A, b = constraints(a, d)
    v, x = simplex_max([1] * len(a), A, b)
    return v, x

if __name__ == '__main__':
    n = int(sys.argv[1]); iters = int(sys.argv[2]); random.seed(int(sys.argv[3]))
    best = (0, None)
    for it in range(iters):
        a = [0.0] + [random.random() for _ in range(n - 1)]; d = random.random() / 2
        v, x = value(a, d); step = 0.05
        while step > 1e-6:
            improved = False
            for _ in range(20):
                a2 = [0.0] + [(t + random.gauss(0, step)) % 1 for t in a[1:]]
                d2 = (d + random.gauss(0, step)) % 1
                v2, x2 = value(a2, d2)
                if v2 > v + 1e-12:
                    a, d, v, x = a2, d2, v2, x2; improved = True; break
            if not improved: step /= 2
        if v > best[0] + 1e-9:
            best = (v, (a, d, x)); print('iter', it, 'mu=%.6f' % v, 'd=%.5f' % d, 'a=', ['%.4f' % t for t in a], 'L=', ['%.4f' % t for t in x], flush=True)
    print('n', n, 'best mu', best[0])
