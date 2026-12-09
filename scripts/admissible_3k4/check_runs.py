# Verifies, on ALL admissible A (exact twists T={+-1,+-2}, 0 in A) in Z/p:
#  (i)  |2.A + T| == 4k - 2 c3,  c3 := |A ∩ (A+v)|, v := 3*2^{-1} mod p
#  (ii) |A+A| + |2.A+T| <= p  (disjointness)
#  (iii) runs m := k - c3 satisfy m <= (p+1-4k)/2
# and reports, per p, min slack of (iii) and the max k reached.
import sys
def adm(A,p,T):
    S={(x+w)%p for x in A for w in A}
    return all(((s-2*y)%p) not in T for s in S for y in A)
for p in map(int,sys.argv[1:]):
    T={1,2,p-1,p-2}; h=(p+1)//2; v=3*h%p
    level=[(0,)]; worst=None; n=0
    while level:
        for A in level:
            k=len(A); As=set(A)
            B={2*a%p for a in A}; BT={(b+t)%p for b in B for t in T}
            S={(x+w)%p for x in A for w in A}
            c3=len(As & {(a+v)%p for a in A})
            assert len(BT)==4*k-2*c3, (p,A)
            assert not (S & BT) and len(S)+len(BT)<=p, (p,A)
            m=k-c3 if c3<k else 0
            sl=(p+1-4*k)/2-m
            assert sl>=0,(p,A); n+=1
            if worst is None or sl<worst[0]: worst=(sl,A)
        nxt=[]
        for A in level:
            for z in range(A[-1]+1,p):
                if adm(A+(z,),p,T): nxt.append(A+(z,))
        level=nxt
    print(f"p={p}: {n} admissible sets checked, (i)-(iii) hold; min slack in (iii) = {worst[0]} at A={worst[1]}")
