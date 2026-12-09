"""Constants for docs/freiman_circle.md (stdlib only).
alpha(eta) is the p->infinity limit of the doubling margin in
Candela--Gonzalez-Sanchez--Grynkiewicz, arXiv:1909.07967, Theorem 1.4:
  alpha = -5/4 + (1/4) sqrt(9 + 8 eta p sin(pi/p) / sin(pi eta/3)),  p sin(pi/p) -> pi (from below).
"""
import math
def alpha(eta, p=None):
    ps = math.pi if p is None else p*math.sin(math.pi/p)
    return -1.25 + 0.25*math.sqrt(9 + 8*eta*ps/math.sin(math.pi*eta/3))
for eta in (1/6, 0.2, 0.2386, 0.25, 1/3):
    print(f"alpha({eta:.4f}) = {alpha(eta):.6f}")
# Theorem 3.3: beta >= ((6+alpha(mu))mu - 1)/2 for admissible E, m(E)=mu>1/6
mu = 0.2
print("mu=1/5: beta_min =", ((6+alpha(mu))*mu-1)/2, " (Theorem A gives 0.1)")
print("five classes: m{c(z)=c(z+1/2)} >=", 5*((6+alpha(mu))*mu-1)/2)
# mu* : root of mu(4+alpha(mu)) = 1  (bisection)
lo, hi = 0.2, 0.25
for _ in range(100):
    mid = (lo+hi)/2
    if mid*(4+alpha(mid)) > 1: hi = mid
    else: lo = mid
print("mu* =", hi, " 1/mu* =", 1/hi, " alpha(mu*) =", alpha(hi))
