import sys
P=int(sys.argv[1]); N=int(sys.argv[2]); MODE=int(sys.argv[3]) if len(sys.argv)>3 else 1
ps=[p for p in range(2,P+1) if all(p%q for q in range(2,int(p**.5)+1))]
idx={p:i for i,p in enumerate(ps)}
def fac(n):
    v=[0]*len(ps)
    for p in ps:
        while n%p==0: v[idx[p]]+=1; n//=p
    return v if n==1 else None
F=[None]*(N+3)
for n in range(1,N+3): F[n]=fac(n)
cons=[[] for _ in ps]
for n in range(1,N+1):
    a,b,c=F[n],F[n+1],F[n+2]
    if a is None or b is None or c is None: continue
    m=max([i for i in range(len(ps)) if a[i] or b[i] or c[i]],default=-1)
    if m<0: continue
    sa=[(i,e) for i,e in enumerate(a) if e];sb=[(i,e) for i,e in enumerate(b) if e];sc=[(i,e) for i,e in enumerate(c) if e]
    cons[m].append((n,sa,sb,sc))
print("primes",len(ps),"constraints",sum(map(len,cons)),flush=True)
lab=[0]*len(ps)
best=[0]
nodes=[0]
def val(s): return sum(lab[i]*e for i,e in s)%5
sys.setrecursionlimit(10000)
def dfs(k):
    nodes[0]+=1
    if k==len(ps): return True
    choices=range(2) if k==0 else range(5)
    for v in choices:
        lab[k]=v; ok=True
        for (n,sa,sb,sc) in cons[k]:
            x=val(sa)
            if x==val(sb)==val(sc) and (MODE==1 or x==0): ok=False;break
        if ok and dfs(k+1): return True
    return False
r=dfs(0)
print("satisfiable" if r else "UNSAT", "nodes",nodes[0], dict(zip(ps,lab)) if r else "")
