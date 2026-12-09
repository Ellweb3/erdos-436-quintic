# generic: K colours, twist set given as function of delta; exact criterion for interval-union colourings of T at resolution N
import sys, time
def solve(N,twists,K,cap,tlimit):
    bad=set((D+e)%N for D in twists for e in (-1,0,1))
    if 0 in bad: return 'trivially-impossible'
    edges_at=[[] for _ in range(N)]
    for k0 in range(N):
        for k1 in range(N):
            for b in bad:
                k2=(b+2*k1-k0)%N; t=(k0,k1,k2); edges_at[max(t)].append(t)
    col=[-1]*N; cnt=[0]*K; t0=time.time()
    def ok(k):
        c=col[k]
        for (a,b,cc) in edges_at[k]:
            if col[a]==c and col[b]==c and col[cc]==c: return False
        return True
    def rec(i,maxc):
        if time.time()-t0>tlimit: raise TimeoutError
        if i==N: return True
        for c in range(min(K,maxc+2)):
            if cnt[c]>=cap: continue
            col[i]=c; cnt[c]+=1
            if ok(i) and rec(i+1,max(maxc,c)): return True
            col[i]=-1; cnt[c]-=1
        return False
    try: r=rec(0,-1)
    except TimeoutError: return 'timeout'
    return col[:] if r else False
mode=sys.argv[1]; N=int(sys.argv[2]); K=int(sys.argv[3]); tl=float(sys.argv[4])
if mode=='single':   # sanity: single twist N/2, balanced 5 colours: arc colouring should be found
    print(solve(N,[N//2],5,N//5,tl))
else:
    res=[]
    for d in range(1,N//2+1):
        r=solve(N,[d,-d,2*d,-2*d],K,N,tl)
        res.append((d,'SOL' if isinstance(r,list) else r))
        if isinstance(r,list): print('SOL',d,r)
    print(N,K,res)
