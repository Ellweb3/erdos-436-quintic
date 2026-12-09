import sys
N=int(sys.argv[1]); MODE=int(sys.argv[2]); base=int(sys.argv[3])  # base: default label of unlisted primes
init=eval(sys.argv[4])
spf=list(range(N+3))
for i in range(2,int((N+2)**.5)+1):
    if spf[i]==i:
        for j in range(i*i,N+3,i):
            if spf[j]==j: spf[j]=i
def first(lab):
    f=[0]*(N+3)
    for n in range(2,N+3):
        p=spf[n]; f[n]=(f[n//p]+lab.get(p,base))%5
    for n in range(1,N+1):
        if f[n]==f[n+1]==f[n+2] and (MODE==1 or f[n]==0): return n
    return N+1
def factors(n):
    s=set()
    while n>1: s.add(spf[n]); n//=spf[n]
    return s
lab=dict(init); cur=first(lab); print("start",cur,flush=True)
while cur<=N:
    cand=set()
    for m in (cur,cur+1,cur+2): cand|=factors(m)
    best=(cur,None,None)
    for p in cand:
        old=lab.get(p,base)
        for v in range(5):
            if v==old: continue
            lab[p]=v; r=first(lab)
            if r>best[0]: best=(r,p,v)
        lab[p]=old
    if best[1] is None: break
    cur,p,v=best; lab[p]=v; print(cur,p,v,flush=True)
print("FINAL",cur,{p:v for p,v in sorted(lab.items()) if v!=base})
