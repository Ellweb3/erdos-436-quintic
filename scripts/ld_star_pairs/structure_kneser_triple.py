"""Is the Prop 5.4 system alone ((A+B), 2A, 2B pairwise disjoint) already UNSAT for 5 colours?
Constraints (cells of Z/N, exact slack): W1 (A+B) n 2A, W2 (A+B) n 2B, and only the DEGENERATE
case x = w of W3/W4, i.e. 2A n 2B = 0 (cells i in A, j in B with 2i-2j in {-1,0,1}).
usage: python structure_kneser_triple.py single N | multi N K TL"""
import sys, threading
from pysat.formula import IDPool
from pysat.card import CardEnc, EncType
from pysat.solvers import Cadical153
from structure_subsets import clauses_for, CLS

def degenerate(N, v, j):
    return [[-v(j, 1, i), -v(j, 2, k)] for i in range(N) for k in range(N) if (2*i - 2*k) % N in (0, 1, N-1)]

def build(N, K, v, pool, sizes):
    cl = []
    for j in range(K):
        cl += clauses_for(N, CLS['W1'] + CLS['W2'], v, j) + degenerate(N, v, j)
        for f in (1, 2):
            lits = [v(j, f, x) for x in range(N)]
            cl += (CardEnc.equals if K > 1 else CardEnc.atleast)(lits, sizes, vpool=pool, encoding=EncType.seqcounter).clauses
    if K > 1:
        for f in (1, 2):
            for x in range(N):
                cl.append([v(j, f, x) for j in range(K)])
                cl += CardEnc.atmost([v(j, f, x) for j in range(K)], 1, vpool=pool, encoding=EncType.pairwise).clauses
    cl.append([v(0, 1, 0)])
    return cl

mode, N = sys.argv[1], int(sys.argv[2])
if mode == 'single':
    best = 0
    for k in range(1, N//2):
        pool = IDPool(); v = lambda j, f, x: pool.id((j, f, x))
        with Cadical153(bootstrap_with=build(N, 1, v, pool, k)) as s:
            if not s.solve(): break
        best = k
    print(f'N={N} Prop5.4-system single maxmin={best} ratio={best/N:.4f}')
else:
    K, tl = int(sys.argv[3]), float(sys.argv[4])
    pool = IDPool(); v = lambda j, f, x: pool.id((j, f, x))
    s = Cadical153(bootstrap_with=build(N, K, v, pool, N // K))
    t = threading.Timer(tl, s.interrupt); t.start(); r = s.solve_limited(expect_interrupt=True); t.cancel()
    print(f'N={N} K={K} Prop5.4-system', {True: 'SAT', False: 'UNSAT', None: 'TIMEOUT'}[r])
