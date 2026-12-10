"""Constants for docs/ld_star_pairs/route_3k4.md (run: python3 route3k4_constants.py).

Grynkiewicz, arXiv:2402.15028v1, Theorem 3.3 (A+B, |A|~|B|): hypotheses
  |A+B| = |A|+|B|+r <= |A| + (1+a)|B| - 3,  b|A| <= |B| <= |A| <= min(c1, cb) p,
  a in (0, 0.212], b (size ratio) in [0.731, 1].
Formulas copied from the LaTeX source (main.tex line 754-755).
"""
mpf = float



def c1(a):
    return (5 - 18*a - 24*a**2 - 8*a**3) / (14 - 9*a - 24*a**2 - 8*a**3)

def cb(a, b):
    num = (-4 - (1 + 12*a)*b + 3*(5 + a - 4*a**2)*b**2
           + (-1 + 3*a - 4*a**3)*b**3 - 4*(1 + a)**3*b**4)
    den = (-4 + 11*b**2 + 11*b**3 - 4*b**5 - 3*a*b*(4 - 5*b**2 + 4*b**4)
           - 12*a**2*(b**2 + b**5) - 4*a**3*(b**3 + b**5))
    return num / den

def cmin(a, b=1):
    return min(c1(a), cb(a, b))

def alpha_of_density(mu, b=1, amax=mpf('0.212')):
    """Largest a in (0, amax] with mu <= min(c1(a), cb(a,b)); None if none."""
    lo, hi = mpf('1e-9'), amax
    if cmin(lo, b) < mu:
        return None
    if cmin(hi, b) >= mu:
        return hi
    for _ in range(200):
        mid = (lo + hi) / 2
        if cmin(mid, b) >= mu:
            lo = mid
        else:
            hi = mid
    return lo

if __name__ == '__main__':
    print('sanity: Cor 3.4 cases (a, b) -> min(c1, cb)')
    for a, b in [(0.021, 0.8), (0.105, 0.8), (1/9, 0.8484)]:
        print(f'  a={a:.4f} b={b}: c1={float(c1(mpf(a))):.6f} cb={float(cb(mpf(a), mpf(b))):.6f}')
    print('ratio b=1: a, c1(a), cb(a,1)')
    for a in [0.01, 0.05, 0.0527, 0.1, 0.105, 0.15, 0.2, 0.212]:
        a = mpf(a)
        print(f'  a={float(a):.4f}: c1={float(c1(a)):.6f} cb={float(cb(a, 1)):.6f}')
    print('density mu -> largest admissible a (b = 1)')
    for mu in [0.15, 1/6, 0.18, 0.2, 0.21, 0.22, 0.23, 0.24, 0.25]:
        r = alpha_of_density(mpf(mu))
        print(f'  mu={mu:.4f}: a={None if r is None else float(r)}')

def a_pair(alpha, lam):
    """Best usable small-doubling constant for a pair with sizes alpha >= beta = lam*alpha.
    Thm 3.3 (lam >= 0.731, density alpha < min(c1, c_lam)) or Thm 1.3 (any ratio, 0.0527)."""
    best = 0.0527
    if lam >= 0.731:
        r = alpha_of_density(alpha, lam)
        if r is not None:
            best = max(best, r)
    return best

def mean_bound(lam):
    """sup of (alpha+beta)/2 = alpha(1+lam)/2 subject to 2 alpha + (2 + a(alpha,lam)) lam alpha <= 1,
    or alpha + beta <= 1/3.  Bisection on alpha (constraint is monotone)."""
    lo, hi = 1/6/(1+lam)*2*0.999, 0.5
    f = lambda al: 2*al + (2 + a_pair(al, lam))*lam*al - 1
    if f(lo) > 0:
        return lo*(1+lam)/2
    for _ in range(200):
        mid = (lo+hi)/2
        if f(mid) <= 0: lo = mid
        else: hi = mid
    return max(lo*(1+lam)/2, 1/6)

if __name__ == '__main__':
    print('balanced fixed point mu** : mu(4 + a(mu)) = 1')
    lo, hi = 0.2, 0.25
    for _ in range(200):
        mid = (lo+hi)/2
        if mid*(4 + alpha_of_density(mid)) <= 1: lo = mid
        else: hi = mid
    print(f'  mu** = {lo:.6f}, a(mu**) = {alpha_of_density(lo):.6f}')
    a5 = alpha_of_density(0.2)
    print(f'  at mu = 1/5: a = {a5:.6f}; o_A+o_B >= (1+a)/5 = {(1+a5)/5:.6f}; sum over 5 colours >= {1+a5:.6f}')
    print('ratio lam = beta/alpha -> bound on (alpha+beta)/2')
    for lam in [0.0, 0.1, 0.25, 0.5, 0.7, 0.731, 0.8, 0.9, 1.0]:
        print(f'  lam={lam:.3f}: mean <= {mean_bound(lam):.6f}')
