import sys, random
MODE=int(sys.argv[4]) if len(sys.argv)>4 else 1
N=int(sys.argv[1]) if len(sys.argv)>1 else 300000
spf=list(range(N+3))
i=2
while i*i<=N+2:
    if spf[i]==i:
        for j in range(i*i,N+3,i):
            if spf[j]==j: spf[j]=i
    i+=1
primes=[p for p in range(2,N+3) if spf[p]==p]
def fvals(lab):
    f=[0]*(N+3)
    for n in range(2,N+3):
        p=spf[n]; f[n]=(f[n//p]+lab.get(p,1))%5
    return f
def first_any(lab):
    f=fvals(lab)
    for n in range(1,N+1):
        if f[n]==f[n+1]==f[n+2] and (MODE==1 or f[n]==0): return n,f[n]
    return None,None
def factors(n):
    s=set()
    while n>1: s.add(spf[n]); n//=spf[n]
    return s
best=0;bestlab=None
random.seed(int(sys.argv[2]) if len(sys.argv)>2 else 1)
for trial in range(int(sys.argv[3]) if len(sys.argv)>3 else 20):
    lab={p:random.randrange(5) for p in primes if p<50}
    cur,_=first_any(lab)
    improved=True
    while improved and cur is not None:
        improved=False
        cand=set()
        for m in (cur,cur+1,cur+2): cand|=factors(m)
        opts=[]
        for p in cand:
            old=lab.get(p,1)
            for v in range(5):
                if v==old: continue
                lab[p]=v
                r,_=first_any(lab)
                if r is None: r=N+1
                opts.append((r,p,v))
            lab[p]=old
        opts.sort(reverse=True)
        if opts and opts[0][0]>cur:
            r,p,v=opts[0]; lab[p]=v; cur=r; improved=True
            if r>N: break
    if cur is None or cur>best:
        best=cur if cur is not None else N+1; bestlab=dict(lab)
        print(trial,best,{p:v for p,v in sorted(lab.items()) if v!=1 and p<10**6},flush=True)
print("BEST",best)
