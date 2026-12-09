# Independent brute-force check of the cell criterion and of alpha(N) for small N (stdlib).
import itertools, sys
def admissible(E, N, delta):
    R = {(D + e) % N for D in (delta, -delta, 2*delta, -2*delta) for e in (-1, 0, 1)}
    return all((i - 2*j + k) % N not in R for i in E for j in E for k in E)
def alpha(N, delta):
    best = 0
    for r in range(1, N + 1):
        found = any(admissible((0,) + c, N, delta) for c in itertools.combinations(range(1, N), r - 1))
        if not found: break
        best = r
    return best
for N in range(5, int(sys.argv[1]) + 1):
    print(N, max(alpha(N, d) for d in range(1, N // 2 + 1)), flush=True)
