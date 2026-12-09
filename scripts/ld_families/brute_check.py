"""Independent brute-force check of alpha.c on small grids with random asymmetric twist sets."""
import itertools, random, subprocess, sys
def adm(A,N,R):
    for x in A:
        for y in A:
            for w in A:
                if (x+w-2*y)%N in R: return False
    return True
def alpha_brute(N,T):
    R={(t+e)%N for t in T for e in (-1,0,1)}
    if 0 in R: return 0
    best=1
    for r in range(2,N+1):
        found=False
        for A in itertools.combinations(range(1,N),r-1):
            if adm((0,)+A,N,R): found=True; break
        if not found: break
        best=r
    return best
random.seed(7); bad=0; cnt=0
for trial in range(300):
    N=random.randint(5,15); k=random.randint(1,3)
    T=[random.randrange(N) for _ in range(k)]
    a=alpha_brute(N,T)
    args=['./alpha2','1',str(N),'list']+sum([['0',str(t)] for t in T],[])
    b=int(subprocess.run(args,capture_output=True,text=True).stdout)
    cnt+=1
    if a!=b: bad+=1; print("MISMATCH",N,T,a,b)
print(f"{cnt} random asymmetric twist sets, N in [5,15]: mismatches = {bad}")
