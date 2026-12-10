"""Tiny check of the normalisation in Theorem K (docs/non_ld.md s.2) on LD(5,1) with arcs:
E[N(Delta(a,a+1,a+2))]  (step 1, exact over a mod 5^M)  must equal
E[N(Delta(a,a+t,a+2t)) | a in p^v Z_p, t in r p^v + p^{v+1} Z_p]  (Monte Carlo), for every v, r.
Delta = C(u l(x)) - 2 C(u l(y)) + C(u l(w)), u uniform unit; N = 5*T_arc."""
import random
from multiplace import T_arc
p, s, M = 5, 1, 9
Q = p**M
def ell(x):
    x %= Q
    if x == 0: return None
    while x % p == 0: x //= p
    return x % (p**s)
random.seed(7)
U = [1,2,3,4]
C = {w: random.randrange(30)/30 for w in U}
cache = {}
def N(t):
    t = round(t % 1, 9)
    if t not in cache: cache[t] = 5*T_arc(t, n=400)
    return cache[t]
def Delta(x, y, w, u):
    return C[u*ell(x) % p] - 2*C[u*ell(y) % p] + C[u*ell(w) % p]
# step 1, exact over a mod 5^6 (deep valuations resolved by M=9 digits)
ex = 0.0; cnt = 0
for a in range(1, p**6+1):
    if None in (ell(a), ell(a+1), ell(a+2)): continue
    for u in U:
        ex += N(Delta(a, a+1, a+2, u)); cnt += 1
print(f"step-1 exact (a mod 5^6): E N = {ex/cnt:.5f}")
for v, r in [(0,1), (0,2), (1,1), (1,3), (2,4)]:
    S = 0.0; n = 40000
    for _ in range(n):
        a = p**v * random.randrange(Q // p**v)
        t = r*p**v + p**(v+1)*random.randrange(Q // p**(v+1))
        u = random.choice(U)
        if None in (ell(a), ell(a+t), ell(a+2*t)): continue
        S += N(Delta(a, a+t, a+2*t, u))
    print(f"v={v} r={r}: Monte Carlo E N = {S/n:.5f}")
