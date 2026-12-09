"""Sanity check of the discrete Theorem A (docs/conjecture_b_prime.md, Prop. 3.1):
for admissible E in Z/N:  |E+E+{0,1}| + 2|2E+{0,1}| <= N,  |E+E+{0,1}| >= min(N, 2|E|),
|2E+{0,1}| = 2|E| - b with b = |2E cap (2E+1)|.  Random greedy-maximal admissible sets.
usage: python3 check_discrete_A.py Nmin Nmax trials seed"""
import random, sys
from probe import greedy
Nmin, Nmax, T, seed = map(int, sys.argv[1:5]); rng = random.Random(seed); n = 0
for N in range(Nmin, Nmax + 1):
    for de in range(1, N // 2 + 1):
        for _ in range(T):
            E = greedy(N, de, rng)
            if not E: continue
            F = {(a + b + t) % N for a in E for b in E for t in (0, 1)}
            G2 = {(2 * a) % N for a in E}
            G = {(g + t) % N for g in G2 for t in (0, 1)}
            b = len(G2 & {(g + 1) % N for g in G2})
            S = (de, -de, 2 * de, -2 * de)
            assert all((g + s) % N not in F for g in G for s in S), (N, de, E)
            assert G <= F and len(F) + 2 * len(G) <= N and len(F) >= min(N, 2 * len(E))
            assert len(G) == 2 * len(G2) - b
            beta = 2 * len(E) - len(G)          # cell analogue of m(E cap (E+1/2))
            assert 6 * len(E) <= N + 2 * beta
            n += 1
print("checked", n, "admissible sets: all inequalities hold")
