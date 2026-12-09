"""Smallest image size |C(U)| for which 0 is NOT forced into the twist set T.
For generic (rationally independent) values of C on the classes of a partition of U, a second
difference C(ua)-2C(ub)+C(uc) vanishes iff ua, ub, uc lie in one class.  So 0 can be avoided with
|C(U)| = r iff U can be r-coloured with no monochromatic scaled triple u*(a,b,c), (a,b,c) in calT.
Backtracking.  usage: python3 mincolours.py"""
from twist import calT_closed, units
import sys
sys.setrecursionlimit(10000)
def mincol(p,s,rmax=8):
    q=p**s; U=units(p,s); trip=set()
    for (a,b,c) in calT_closed(p,s):
        for u in U: trip.add(frozenset((u*a%q,u*b%q,u*c%q)))
    trip=[t for t in trip]
    if any(len(t)==1 for t in trip): return 'never (a triple is constant)', None
    by={x:[t for t in trip if x in t] for x in U}
    order=sorted(U,key=lambda x:-len(by[x]))
    for r in range(1,rmax+1):
        col={}
        def ok(x):
            for t in by[x]:
                cs={col.get(y) for y in t}
                if len(cs)==1 and None not in cs: return False
            return True
        def bt(i,used):
            if i==len(order): return True
            x=order[i]
            for c in range(min(used+1,r)):
                col[x]=c
                if ok(x) and bt(i+1,max(used,c+1)): return True
                del col[x]
            return False
        if bt(0,0): return r, dict(col)
    return f'>{rmax}', None
for p,s in [(3,1),(3,2),(3,3),(5,1),(7,1),(11,1),(13,1),(17,1),(19,1),(23,1),(5,2),(7,2)]:
    r,col=mincol(p,s)
    print(f"p={p} s={s} |U|={(p-1)*p**(s-1)}: min |C(U)| avoiding 0 in T = {r}" + (f"  e.g. {col}" if col and (p-1)*p**(s-1)<=12 else ""),flush=True)
