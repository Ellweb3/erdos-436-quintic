# Exact problem B(3,1) for interval-union colourings of T (cells [k/N,(k+1)/N)), D=1.
# 5-colour Z/N, each colour exactly N/5 cells, such that no k0,k1,k2 same colour with
# k0-2k1+k2 in {D+e : D in {+-delta, +-2delta}, e in {-1,0,1}}  (exact criterion for interval unions).
import sys, time, os
BAL=os.environ.get("BAL","1")=="1"
sys.setrecursionlimit(10000)
def solve(N,delta,tlimit):
    bad=set()
    for D in (delta,-delta,2*delta,-2*delta):
        for e in (-1,0,1): bad.add((D+e)%N)
    if 0 in bad: return None
    # hyperedges as triples; index by max element for checking in order
    edges_at=[[] for _ in range(N)]
    for k0 in range(N):
        for k1 in range(N):
            for b in bad:
                k2=(b+2*k1-k0)%N
                t=(k0,k1,k2)
                m=max(t)
                edges_at[m].append(t)
    col=[-1]*N; cnt=[0]*5; cap=(N//5 if BAL else N); t0=time.time()
    order=list(range(N))
    def ok(k):
        c=col[k]
        for (a,b,cc) in edges_at[k]:
            if col[a]==c and col[b]==c and col[cc]==c: return False
        return True
    res=[None]
    def rec(i,maxc):
        if time.time()-t0>tlimit: raise TimeoutError
        if i==N: res[0]=col[:]; return True
        k=order[i]
        for c in range(min(5,maxc+2)):
            if cnt[c]>=cap: continue
            col[k]=c; cnt[c]+=1
            if ok(k) and rec(i+1,max(maxc,c)): return True
            col[k]=-1; cnt[c]-=1
        return False
    try:
        r=rec(0,-1)
    except TimeoutError:
        return 'timeout'
    return res[0] if r else False
for N in [int(x) for x in sys.argv[1].split(',')]:
    out=[]
    for delta in range(1,N//2+1):
        r=solve(N,delta,float(sys.argv[2]))
        if r is None: continue
        out.append((delta, 'SOL' if isinstance(r,list) else r))
        if isinstance(r,list): print("SOLUTION",N,delta,r,flush=True)
    print(N,out,flush=True)
