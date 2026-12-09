# D=1 discretised search: E subset Z/N, one element per coset of <N/5>, colours E+jN/5.
# Continuous version: E_cont = union of [k/N,(k+1)/N). Delta=d/N is in B iff {d-1,d,d+1} disjoint from T={e0-2e1+e2}.
import itertools, random, sys
def T_of(E,N):
    S=set()
    for a in E:
        for b in E:
            for c in E: S.add((a-2*b+c)%N)
    return S
def ok_ds(T,N):
    good=[]
    for d in range(1,N):
        bad=False
        for D in (d,-d,2*d,-2*d):
            for e in (-1,0,1):
                if (D+e)%N in T: bad=True;break
            if bad:break
        if not bad: good.append(d)
    return good
best=None
for N in (15,20,25,30,35,40):
    M=N//5
    cnt=0;found=0
    for sig in itertools.product(range(5),repeat=M):
        if sig[0]!=0: continue
        E=[w+s*M for w,s in enumerate(sig)]
        T=T_of(E,N)
        g=ok_ds(T,N)
        cnt+=1
        if g:
            found+=1
            if found<=3: print(N,E,g,len(T))
    print("N",N,"checked",cnt,"found",found,flush=True)
