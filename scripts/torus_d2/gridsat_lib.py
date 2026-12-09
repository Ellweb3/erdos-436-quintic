"""helpers shared by above.py (same encoding as gridsat.py) with a per-call time limit."""
import threading
from pysat.solvers import Cadical153
from pysat.card import CardEnc, EncType
from pysat.formula import IDPool

def forbidden(N1, N2, T, slack):
    S = [(ex, ey) for ex in (-1, 0, 1) for ey in (-1, 0, 1)] if slack else [(0, 0)]
    return {((tx+ex) % N1, (ty+ey) % N2) for (tx, ty) in T for (ex, ey) in S}

def twists(dx, dy, N1, N2, four):
    T = [(dx % N1, dy % N2), ((2*dx) % N1, (2*dy) % N2)]
    if four: T += [((-dx) % N1, (-dy) % N2), ((-2*dx) % N1, (-2*dy) % N2)]
    return T

def triples(N1, N2, R):
    n = N1*N2; out = set()
    for a in range(n):
        a1, a2 = divmod(a, N2)
        for b in range(n):
            b1, b2 = divmod(b, N2)
            for (r1, r2) in R:
                out.add(frozenset((a, b, ((r1+2*b1-a1) % N1)*N2 + (r2+2*b2-a2) % N2)))
    return out

def check_set(N1, N2, R, A):
    A = set(A)
    for a in A:
        for b in A:
            for (r1, r2) in R:
                if (((r1+2*(b//N2)-a//N2) % N1)*N2 + (r2+2*(b % N2)-a % N2) % N2) in A: return False
    return True

def solve_single_to(N1, N2, R, k, timeout):
    n = N1*N2
    if (0, 0) in R: return 'UNSAT'
    s = Cadical153(); pool = IDPool(start_from=n+1)
    for t in triples(N1, N2, R): s.add_clause([-(i+1) for i in t])
    s.add_clause([1])
    for c in CardEnc.atleast(lits=list(range(1, n+1)), bound=k, vpool=pool, encoding=EncType.seqcounter).clauses: s.add_clause(c)
    timer = threading.Timer(timeout, lambda: s.interrupt()); timer.start()
    r = s.solve_limited(expect_interrupt=True); timer.cancel()
    if r is None: res = 'TIMEOUT'
    elif r:
        A = [i for i in range(n) if s.get_model()[i] > 0]
        res = 'SAT-verified' if check_set(N1, N2, R, A) else 'SAT-BUG'
    else: res = 'UNSAT'
    s.delete(); return res

def solve_colour_to(N1, N2, R, timeout, k=5):
    """balanced k-colouring (classes exactly cells/k), every class admissible; returns (status, colouring)."""
    n = N1*N2; assert n % k == 0
    if (0, 0) in R: return 'UNSAT', None
    var = lambda i, j: i*k + j + 1
    pool = IDPool(start_from=k*n+1); s = Cadical153()
    for i in range(n):
        s.add_clause([var(i, j) for j in range(k)])
        for j in range(k):
            for j2 in range(j+1, k): s.add_clause([-var(i, j), -var(i, j2)])
    for t in triples(N1, N2, R):
        for j in range(k): s.add_clause([-var(i, j) for i in t])
    for j in range(k):
        for c in CardEnc.equals([var(i, j) for i in range(n)], bound=n//k, vpool=pool, encoding=EncType.seqcounter).clauses: s.add_clause(c)
    s.add_clause([var(0, 0)])
    timer = threading.Timer(timeout, lambda: s.interrupt()); timer.start()
    r = s.solve_limited(expect_interrupt=True); timer.cancel()
    col = None
    if r is None: st = 'TIMEOUT'
    elif r:
        m = s.get_model(); col = [next(j for j in range(k) if m[var(i, j)-1] > 0) for i in range(n)]
        st = 'SAT-verified' if all(check_set(N1, N2, R, [i for i in range(n) if col[i] == j]) for j in range(k)) else 'SAT-BUG'
    else: st = 'UNSAT'
    s.delete(); return st, col

def alpha_exact(N1, N2, R):
    """exact single-class maximum by incremental SAT (no timeout; small grids only)."""
    n = N1*N2
    if (0, 0) in R: return 0
    best = 0; k = 1
    while True:
        s = Cadical153(); pool = IDPool(start_from=n+1)
        for t in triples(N1, N2, R): s.add_clause([-(i+1) for i in t])
        s.add_clause([1])
        for c in CardEnc.atleast(list(range(1, n+1)), bound=k, vpool=pool, encoding=EncType.seqcounter).clauses: s.add_clause(c)
        if not s.solve(): s.delete(); return best
        A = [i for i in range(n) if s.get_model()[i] > 0]; s.delete()
        assert check_set(N1, N2, R, A); best = len(A); k = best+1
