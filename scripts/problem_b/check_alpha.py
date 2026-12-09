# Independent check of alpha(N) (no precomputed masks): incremental DFS that tests every
# new triple directly against the cell criterion.  Also verifies that a witness set of size
# floor(N/6) exists.  usage: python3 check_alpha.py Nmin Nmax [half]
#   'half' = only the twists {+d,+2d} (the doc's Conjecture B form) instead of {+-d,+-2d}.
import sys
def run(N, half):
    best_all = (0, None, None)
    for delta in range(1, N):
        if not half and delta > N // 2: break
        tw = (delta, 2*delta) if half else (delta, -delta, 2*delta, -2*delta)
        R = {(D + e) % N for D in tw for e in (-1, 0, 1)}
        if 0 in R: continue
        best = [0, None]
        def ok_add(S, v):
            T = S + [v]
            for a in T:
                for b in T:
                    if (a - 2*b + v) % N in R or (a - 2*v + b) % N in R or (v - 2*a + b) % N in R:
                        return False
            return (v - 2*v + v) % N not in R
        def dfs(S, start):
            if len(S) > best[0]: best[0], best[1] = len(S), list(S)
            if len(S) + (N - start) <= best[0]: return
            for v in range(start, N):
                if len(S) + (N - v) <= best[0]: return
                if ok_add(S, v):
                    S.append(v); dfs(S, v + 1); S.pop()
        dfs([0], 1)
        if best[0] > best_all[0]: best_all = (best[0], delta, best[1])
    return best_all
half = len(sys.argv) > 3 and sys.argv[3] == 'half'
for N in range(int(sys.argv[1]), int(sys.argv[2]) + 1):
    a, dl, S = run(N, half)
    print(N, 'alpha', a, 'floor(N/6)', N // 6, 'delta', dl, 'witness', S, flush=True)
