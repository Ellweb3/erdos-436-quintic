"""Brute-force check of alpha.c on small 2-D grids (asymmetric twist sets)."""
import itertools, random, subprocess
def alpha_brute(N1,N2,T):
    R={((tx+ex)%N1,(ty+ey)%N2) for tx,ty in T for ex in (-1,0,1) for ey in (-1,0,1)}
    if (0,0) in R: return 0
    cells=[(i,j) for i in range(N1) for j in range(N2)]
    def adm(A):
        return not any(((x[0]+w[0]-2*y[0])%N1,(x[1]+w[1]-2*y[1])%N2) in R for x in A for y in A for w in A)
    best=1
    for r in range(2,len(cells)+1):
        if not any(adm(((0,0),)+A) for A in itertools.combinations(cells[1:],r-1)): break
        best=r
    return best
random.seed(3); bad=0
for _ in range(60):
    N1=random.randint(3,4); N2=random.randint(3,4); k=random.randint(1,2)
    T=[(random.randrange(N1),random.randrange(N2)) for _ in range(k)]
    a=alpha_brute(N1,N2,T)
    b=int(subprocess.run(['./alpha',str(N1),str(N2),'list']+[str(v) for t in T for v in t],capture_output=True,text=True).stdout)
    if a!=b: bad+=1; print("MISMATCH",N1,N2,T,a,b)
print("2-D random checks (grids 3..4 x 3..4): mismatches =",bad)
