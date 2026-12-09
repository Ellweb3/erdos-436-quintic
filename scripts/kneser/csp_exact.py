import sys,time
N=int(sys.argv[1]); MODE=int(sys.argv[2]) if len(sys.argv)>2 else 1
M=N+2
spf=list(range(M+1))
for i in range(2,int(M**.5)+1):
    if spf[i]==i:
        for j in range(i*i,M+1,i):
            if spf[j]==j: spf[j]=i
ps=[p for p in range(2,M+1) if spf[p]==p]
free=set(p for p in ps if 2*p>M)   # appear only once in [1,M]
vs=[p for p in ps if p not in free]
idx={p:i for i,p in enumerate(vs)}
def fac(n):
    d={}
    while n>1:
        p=spf[n]; d[p]=d.get(p,0)+1; n//=p
    return d
cons=[[] for _ in vs]
for n in range(1,N+1):
    fs=[fac(n),fac(n+1),fac(n+2)]
    if any(p in free for d in fs for p in d): continue
    allp=[idx[p] for d in fs for p in d]
    if not allp:
        continue
    m=max(allp)
    cons[m].append(tuple(tuple((idx[p],e) for p,e in d.items()) for d in fs))
print("N",N,"vars",len(vs),"free",len(free),"constraints",sum(map(len,cons)),flush=True)
lab=[0]*len(vs); nodes=[0]; t0=time.time()
def val(s):
    t=0
    for i,e in s: t+=lab[i]*e
    return t%5
sys.setrecursionlimit(100000)
def dfs(k):
    nodes[0]+=1
    if k==len(vs): return True
    for v in (range(2) if k==0 else range(5)):
        lab[k]=v; ok=True
        for (sa,sb,sc) in cons[k]:
            x=val(sa)
            if x==val(sb) and x==val(sc) and (MODE==1 or x==0): ok=False;break
        if ok and dfs(k+1): return True
    return False
r=dfs(0)
print("SAT" if r else "UNSAT","nodes",nodes[0],"time %.1f"%(time.time()-t0))
if r: print({p:lab[idx[p]] for p in vs})
if r:
    L={p:lab[idx[p]] for p in vs}
    f=[0]*(M+1)
    for n in range(2,M+1):
        p=spf[n]
        if p==n and p in free:
            # choose label avoiding mono triples with already-known neighbours (neighbours < p known; > p computed later, so check after)
            L[p]=None
        f[n]=0
    # free primes: choose label avoiding values forced by neighbours (neighbours are not divisible by p, all their primes < p or other free primes)
    def F(n):
        t=0
        while n>1:
            p=spf[n]; t+=L[p]; n//=p
        return t%5
    for p in sorted(free):
        nb={}
        bad=set()
        for (a,b) in ((p-2,p-1),(p-1,p+1),(p+1,p+2)):
            if a>=1 and b<=M:
                try:
                    va,vb=F(a),F(b)
                    if va==vb: bad.add(va)
                except TypeError: pass
        L[p]=min(set(range(5))-bad)
    # full check
    fv=[0]+[F(n) for n in range(1,M+1)]
    bads=[n for n in range(1,N+1) if fv[n]==fv[n+1]==fv[n+2] and (MODE==1 or fv[n]==0)]
    print("verify: violations",bads[:5]); print("NONZERO",{p:v for p,v in sorted(L.items()) if v!=0})
