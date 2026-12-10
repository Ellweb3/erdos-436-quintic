"""Which LD*(3,1) patterns are needed? (route_structure.md, NUMERICAL)
Pattern classes (x, y, w) with y the midpoint, up to reversal x<->w:
  W1=(1,1,2): (A+B) n 2A = 0     W2=(1,2,2): (A+B) n 2B = 0
  W3=(1,2,1): (A+A) n 2B = 0     W4=(2,1,2): (B+B) n 2A = 0
Cells of Z/N with exact slack (i+k-2j in {-1,0,1}). For every subset S of {W1..W4}:
  single: max min(|A|,|B|) (one colour);  multi: balanced K-colouring SAT/UNSAT.
usage: python structure_subsets.py single N  |  python structure_subsets.py multi N K [TL]
"""
import sys, itertools, threading
from pysat.formula import IDPool
from pysat.card import CardEnc, EncType
from pysat.solvers import Cadical153

CLS = {'W1': [(1,1,2),(2,1,1)], 'W2': [(1,2,2),(2,2,1)], 'W3': [(1,2,1)], 'W4': [(2,1,2)]}

def triples(N, words):
    out = set()
    for i in range(N):
        for j in range(N):
            for d in (-1, 0, 1):
                k = (2*j - i + d) % N
                for e in words:
                    out.add((frozenset([(e[0], i), (e[2], k)]), (e[1], j)))
    return out

def clauses_for(N, words, v, j):
    cl = []
    for ends, mid in triples(N, words):
        lits = {-v(j, f, x) for f, x in ends} | {-v(j, *mid)}
        cl.append(sorted(lits))
    return cl

def single(N, words):
    best = 0
    for k in range(1, N//3 + 2):
        pool = IDPool(); v = lambda j, f, x: pool.id((f, x))
        cl = clauses_for(N, words, v, 0)
        for f in (1, 2):
            cl += CardEnc.atleast([v(0, f, x) for x in range(N)], k, vpool=pool, encoding=EncType.seqcounter).clauses
        cl.append([v(0, 1, 0)])
        with Cadical153(bootstrap_with=cl) as s:
            if not s.solve(): break
        best = k
    return best

def multi(N, K, words, tl):
    pool = IDPool(); v = lambda j, f, x: pool.id((j, f, x))
    cl = []
    for f in (1, 2):
        for x in range(N):
            cl.append([v(j, f, x) for j in range(K)])
            cl += CardEnc.atmost([v(j, f, x) for j in range(K)], 1, vpool=pool, encoding=EncType.pairwise).clauses
    for j in range(K):
        for f in (1, 2):
            cl += CardEnc.equals([v(j, f, x) for x in range(N)], N//K, vpool=pool, encoding=EncType.seqcounter).clauses
        cl += clauses_for(N, words, v, j)
    cl.append([v(0, 1, 0)])
    s = Cadical153(bootstrap_with=cl)
    t = threading.Timer(tl, s.interrupt); t.start()
    r = s.solve_limited(expect_interrupt=True); t.cancel(); s.delete()
    return {True: 'SAT', False: 'UNSAT', None: 'TIMEOUT'}[r]

if __name__ == '__main__':
    mode = sys.argv[1]; N = int(sys.argv[2])
    for r in range(1, 5):
        for S in itertools.combinations(sorted(CLS), r):
            words = [w for c in S for w in CLS[c]]
            if mode == 'single':
                b = single(N, words); print(f'N={N} {"+".join(S):12s} maxmin={b} ratio={b/N:.4f}', flush=True)
            else:
                K = int(sys.argv[3]); tl = float(sys.argv[4]) if len(sys.argv) > 4 else 300
                print(f'N={N} K={K} {"+".join(S):12s} {multi(N, K, words, tl)}', flush=True)
