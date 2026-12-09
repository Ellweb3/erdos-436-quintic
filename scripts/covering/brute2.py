"""Independent brute force for wcover2 (two twists {1,2}), small p: counts and min C per k."""
import itertools, sys
p = int(sys.argv[1]); K = int(sys.argv[2])
def W(A): return {(x+y-2*z) % p for x in A for y in A for z in A}
def C(w):
    best = 0
    for q in range(1, p):
        b = 0
        while b < p-1 and (q*(b+1)) % p in w: b += 1
        a = 0
        while a < p-1 and (-q*(a+1)) % p in w: a += 1
        best = max(best, min(a+2*b, 2*a+b))
    return best
cnt = 0; mc = 10**9
for rest in itertools.combinations(range(1, p), K-1):
    A = (0,)+rest; w = W(A)
    if 1 in w or 2 in w: continue
    cnt += 1; mc = min(mc, C(w))
print(f"p={p} k={K} sets={cnt} minC={mc}")
