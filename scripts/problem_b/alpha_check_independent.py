# Independent check: E subset of Z/N (cells), shift d in Z/N. Forbidden second differences x+w-2y in
# T = ({d,-d,2d,-2d} + {-1,0,1}) mod N  (cell slack). E admissible iff no x,y,w in E (repetition allowed) hits T.
# Checks the upper bound max |E| <= floor(N/6): admissibility is hereditary, so test all sets of size floor(N/6)+1.
# (Independent of cells.c's search; shares the +-1 cell-slack criterion.) Verified for 5 <= N <= 40.
import itertools, sys
def admissible(E, T, N):
    for y in E:
        for x in E:
            for w in E:
                if (x+w-2*y) % N in T: return False
    return True
for N in range(5, int(sys.argv[1])+1):
    m = N//6 + 1; found = None
    for d in range(N):
        T = {(s*d+e) % N for s in (1,-1,2,-2) for e in (-1,0,1)}
        if 0 in T: continue
        for rest in itertools.combinations(range(1, N), m-1):   # WLOG 0 in E (translation)
            E = (0,)+rest
            if admissible(E, T, N): found=(d,E); break
        if found: break
    print(N, 'max>floor(N/6)?', bool(found), found or '')
