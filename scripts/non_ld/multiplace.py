"""Tiny check (docs/non_ld.md s.6): a labelling that reads the unit part at two places,
phi(x) = C(u l(x)) + D*[l(x) == l(x+1)]  (p = 3, s = 1, arcs colouring, k = 5),
violates (D_2): by Cor. 1.2 of dp_axiom.md, (D_2) would force P(X_0=X_2=X_4) = P(X_0=X_1=X_2).
Exact computation: P(X_0=X_h=X_2h | twist) = N_arc(twist) with N_arc(t) = 5*T_I(t), I = [0,1/5);
the twist law is computed exactly over a mod 3^M (M = 12; cells where a needed digit is unresolved
are counted separately and their mass is printed)."""
from fractions import Fraction as Fr
import itertools
p, M = 3, 12
Q = p**M
def ell(x):
    x %= Q
    if x == 0: return None
    while x % p == 0: x //= p
    return x % p
def T_arc(t, L=Fr(1,5), n=2000):
    # T_I(t) = int int 1_I(x)1_I(y)1_I(2y-x+t) dx dy, I=[0,L); numeric (midpoint rule), t in [0,1)
    s = 0.0; h = float(L)/n; Lf=float(L)
    for i in range(n):
        x = (i+.5)*h
        # y in [0,L), need (2y - x + t) mod 1 in [0,L): measure of such y
        tot = 0.0
        for k in (-2,-1,0,1,2):
            lo = (x - t + k)/2; hi = (x - t + k + Lf)/2
            a, b = max(lo,0.0), min(hi,Lf)
            if b > a: tot += b-a
        s += tot*h
    return s
def prun(h, C, D):
    tw = {}; unres = 0
    for a in range(Q):
        ls = [ell(a + i*h) for i in range(2*h + 2)]
        if None in ls: unres += 1; continue
        for u in (1, 2):
            phi = lambda i: (C[(u*ls[i]) % p] + (D if ls[i] == ls[i+1] else 0))
            t = (phi(0) - 2*phi(h) + phi(2*h)) % 1
            tw[t] = tw.get(t, 0) + Fr(1, 2*Q)
    return sum(float(w)*5*T_arc(float(t)) for t, w in tw.items()), unres/Q
if __name__ == '__main__':
  C = {1: Fr(0), 2: Fr(1,3)}
  for D in (Fr(0), Fr(1,7), Fr(1,4)):
    r1, u1 = prun(1, C, D); r2, u2 = prun(2, C, D)
    print(f"D={D}: P(X0=X1=X2)={r1:.5f}  P(X0=X2=X4)={r2:.5f}  (unresolved mass {u1:.1e},{u2:.1e})")
