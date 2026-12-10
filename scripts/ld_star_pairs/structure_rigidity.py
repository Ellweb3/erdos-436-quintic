"""Rigidity test for LD*(3,1) pairs (docs/ld_star_pairs/route_structure.md, NUMERICAL).
Cells of Z/N with the exact slack criterion (cells i,j,k carry x+w=2y iff i+k-2j in {-1,0,1} mod N).
single N k : enumerate ALL single-colour pairs (A,B), |A| = |B| = k, satisfying the six LD*(3,1) patterns
             (A,B fixed up to the common translation x -> x+1: we impose 0 in A), and report how many are
             translates B = A + t, B = -A + t, or neither.
multi N K  : enumerate all balanced K-colourings (c1, c2) (up to common translation and colour relabelling
             of c1 restricted by c1(0)=0) and report whether c2 = c1(. - t) (up to relabel) for some t.
"""
import sys, itertools
from pysat.formula import IDPool
from pysat.card import CardEnc, EncType
from pysat.solvers import Cadical153

WORDS = [w for w in itertools.product((1, 2), repeat=3) if len(set(w)) > 1]

def bad_triples(N):
    out = set()
    for i in range(N):
        for j in range(N):
            for d in (-1, 0, 1):
                k = (2*j - i + d) % N
                for e in WORDS:
                    out.add(tuple(sorted([(e[0], i), (e[2], k)])) + ((e[1], j),))
    return out

def single(N, k, limit=10**6):
    pool = IDPool(); v = lambda f, x: pool.id((f, x))
    cl = [[-v(a[0], a[1]), -v(b[0], b[1]), -v(c[0], c[1])] for a, b, c in bad_triples(N)]
    for f in (1, 2):
        lits = [v(f, x) for x in range(N)]
        cl += CardEnc.equals(lits, k, vpool=pool, encoding=EncType.seqcounter).clauses
    cl.append([v(1, 0)])
    s = Cadical153(bootstrap_with=cl)
    sols = []
    while s.solve() and len(sols) < limit:
        m = set(l for l in s.get_model() if l > 0)
        A = frozenset(x for x in range(N) if v(1, x) in m); B = frozenset(x for x in range(N) if v(2, x) in m)
        sols.append((A, B))
        s.add_clause([-v(1, x) for x in A] + [-v(2, x) for x in B] + [v(1, x) for x in range(N) if x not in A] + [v(2, x) for x in range(N) if x not in B])
    tr = rf = 0; other = []
    for A, B in sols:
        if any(B == frozenset((a + t) % N for a in A) for t in range(N)): tr += 1
        elif any(B == frozenset((t - a) % N for a in A) for t in range(N)): rf += 1
        else: other.append((sorted(A), sorted(B)))
    print(f'single N={N} k={k}: {len(sols)} solutions; translates {tr}, reflections {rf}, other {len(other)}')
    for o in other[:6]: print('   other:', o)
    return sols

if __name__ == '__main__':
    mode, N, k = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    single(N, k)
