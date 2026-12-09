"""For LD(p,s) on the circle with C : U -> (1/N)Z, search C (random restarts + hill climbing)
maximising alpha(T_C) = largest admissible cell set at resolution N (alpha.c, exact).
A balanced 5-colouring needs alpha >= N/5.  usage: python3 ld_search.py p s N iters seed"""
import sys, random, subprocess
from twist import twistset, units
p,s,N,iters,seed=map(int,sys.argv[1:6]); random.seed(seed)
q=p**s; U=units(p,s); cache={}
def alpha(C):
    T=sorted(twistset(p,s,C,N))
    key=tuple(T)
    if key in cache: return cache[key],T
    if 0 in T: cache[key]=0; return 0,T
    args=['./alpha2','1',str(N),'list']+sum([['0',str(t)] for t in T],[])
    a=int(subprocess.run(args,capture_output=True,text=True).stdout); cache[key]=a; return a,T
best=(-1,None,None)
for it in range(iters):
    C={u:random.randrange(N) for u in U}; C[1]=0
    a,T=alpha(C)
    for step in range(60):           # hill climb
        u=random.choice(U[1:]); old=C[u]; C[u]=random.randrange(N)
        a2,T2=alpha(C)
        if a2>=a: a,T=a2,T2
        else: C[u]=old
    if a>best[0]: best=(a,dict(C),T)
a,C,T=best
print(f"p={p} s={s} N={N}: best alpha={a} (N/5={N/5:.1f}, N/6={N/6:.2f}) |T|={len(T)} C={C} T={T}")
