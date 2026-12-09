"""Sanity checks for docs/cov_limit.md (section 1). Pure Python, no numpy.
(a) Fourier identity T_f(s) = sum_r fhat(r)^2 fhat(-2r) e(rs) on Z/N (exact finite analogue).
(b) Non-semicontinuity of T under weak-* limits. A = [0,1/6) as M/6 cells of Z/M.
    The pull-back f_n(x) = A(x mod M) on Z/(nM) at twist s (cells), n s = M/3 mod M,
    has T = T_A(1/3) = 0 for every n, while f_n -> 1/6 weak-* with T_{1/6}(.) = 1/216.
    At n s = 0 instead: T = T_A(0) = 1/72 > 1/216.
Run: python3 fourier_check.py
"""
import cmath, random
random.seed(1)

def T_direct(f, s):
    N = len(f); tot = 0.0
    for y in range(N):
        if f[y] == 0: continue
        acc = 0.0
        for x in range(N):
            acc += f[x] * f[(2*y - x + s) % N]
        tot += acc * f[y]
    return tot / N**2

def T_fourier(f, s):
    N = len(f)
    fh = [sum(f[x] * cmath.exp(-2j*cmath.pi*r*x/N) for x in range(N)) / N for r in range(N)]
    return sum(fh[r]**2 * fh[(-2*r) % N] * cmath.exp(2j*cmath.pi*r*s/N) for r in range(N)).real

N = 97; err = 0.0
for _ in range(5):
    f = [random.random() for _ in range(N)]; s = random.randrange(N)
    err = max(err, abs(T_direct(f, s) - T_fourier(f, s)))
print(f"(a) Fourier identity on Z/97, 5 random f in [0,1]: max |direct - Fourier| = {err:.2e}")

M = 60
A = [1.0 if x < M // 6 else 0.0 for x in range(M)]
print(f"(b) T_A(1/3) = {T_direct(A, M//3):.6f}, T_A(0) = {T_direct(A, 0):.6f}  [1/72 = {1/72:.6f}; cell error O(1/M)]")
print(f"    constant 1/6 (weak-* limit): T = {1/216:.6f}")
for n in (2, 3, 5):
    fn = [A[x % M] for x in range(n*M)]  # circle point x/(nM) -> n*x/(nM) = x/M
    # twist s cells of Z/(nM) = s/(nM); n*s/(nM) = s/M, so s = M/3 gives n*twist = 1/3
    print(f"    n={n}: T_fn(twist with n*t=1/3) = {T_direct(fn, M//3):.6f}, T_fn(t=0) = {T_direct(fn, 0):.6f}, mean = {sum(fn)/len(fn):.4f}")
