# independent brute force: count admissible A (0 in A) by size in Z/p, T={+-1,+-2}
import sys, itertools
def adm(A,p,T):
    S={(x+w)%p for x in A for w in A}
    return all(((s-2*y)%p) not in T for s in S for y in A)
for p in map(int,sys.argv[1:]):
    T={1%p,2%p,(-1)%p,(-2)%p}
    cnt={}
    # grow sets incrementally (admissibility is hereditary)
    level=[(0,)]
    k=1
    while level:
        cnt[k]=len(level)
        nxt=[]
        for A in level:
            for z in range(A[-1]+1,p):
                B=A+(z,)
                if adm(B,p,T): nxt.append(B)
        level=nxt; k+=1
    print(p,cnt)
