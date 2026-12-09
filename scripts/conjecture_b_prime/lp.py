"""Exact rational LP (dense simplex, Bland's rule) for the measure inequalities of
docs/conjecture_b_prime.md.  maximise c.x  s.t.  A x <= b, x >= 0 (b >= 0 so origin feasible).
Usage: python3 lp.py   (prints the LP optima for the inequality systems of the note)."""
from fractions import Fraction as Fr

def simplex_max(c, A, b):
    m, n = len(A), len(c)
    T = [[Fr(x) for x in A[i]] + [Fr(int(j == i)) for j in range(m)] + [Fr(b[i])] for i in range(m)]
    z = [Fr(-x) for x in c] + [Fr(0)] * m + [Fr(0)]
    basis = [n + i for i in range(m)]
    while True:
        piv = next((j for j in range(n + m) if z[j] < 0), None)
        if piv is None: break
        best = None
        for i in range(m):
            if T[i][piv] > 0:
                r = T[i][-1] / T[i][piv]
                if best is None or r < best[0] or (r == best[0] and basis[i] < basis[best[1]]):
                    best = (r, i)
        if best is None: raise ValueError("unbounded")
        i = best[1]; p = T[i][piv]; T[i] = [x / p for x in T[i]]
        for k in range(m):
            if k != i and T[k][piv] != 0:
                f = T[k][piv]; T[k] = [a - f * bb for a, bb in zip(T[k], T[i])]
        f = z[piv]; z = [a - f * bb for a, bb in zip(z, T[i])]
        basis[i] = piv
    x = [Fr(0)] * (n + m)
    for i in range(m): x[basis[i]] = T[i][-1]
    return z[-1], x[:n]

def system(K, use_M1):
    """variables: mu_0..mu_K, g_1..g_K  (g_k = m(D^k E)).  Constraints valid for every admissible E
    (all PROVED in the note); constraints for k >= K are dropped, so the optimum is a valid upper bound."""
    nm = K + 1; ng = K; n = nm + ng
    mu = lambda k: k; g = lambda k: nm + k - 1
    rows, rhs = [], []
    def add(coefs, r):
        row = [Fr(0)] * n
        for j, v in coefs: row[j] += Fr(v)
        rows.append(row); rhs.append(Fr(r))
    add([(mu(0), 6), (mu(1), -2)], 1)                       # L0 (Theorem A)
    for k in range(1, K):                                    # L_k
        add([(mu(k), 5), (mu(k + 1), -2), (g(k), 1)], 1)
    for k in range(K):                                       # mu_{k+1} <= mu_k
        add([(mu(k + 1), 1), (mu(k), -1)], 0)
    # g_1 = 2 mu_0 - mu_1  (two inequalities)
    add([(g(1), 1), (mu(0), -2), (mu(1), 1)], 0)
    add([(g(1), -1), (mu(0), 2), (mu(1), -1)], 0)
    for k in range(1, K):                                    # g_k nondecreasing
        add([(g(k), 1), (g(k + 1), -1)], 0)
    if use_M1 and K >= 2:
        add([(mu(1), 1), (g(2), 1), (g(1), 2)], 1)          # M1 (valid only if mu_1 > 0; the optimum has mu_1 = 1/4)
    c = [Fr(0)] * n; c[mu(0)] = Fr(1)
    return c, rows, rhs

if __name__ == "__main__":
    for K in (1, 2, 3, 4, 6):
        for M in (False, True):
            v, x = simplex_max(*system(K, M))
            print(f"K={K} M1={M}: sup mu = {v} = {float(v):.5f}; mu_k = {[str(t) for t in x[:K+1]]}")
