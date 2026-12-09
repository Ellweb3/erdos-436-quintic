# 2D interval-union (grid cells) version of Problem B(3,1), 5 colours unbalanced, exact criterion with slack {-1,0,1}^2
import sys,time
N=int(sys.argv[1]); K=int(sys.argv[2]); tl=float(sys.argv[3])
cells=[(i,j) for i in range(N) for j in range(N)]; idx={c:n for n,c in enumerate(cells)}
def solve(d):
    tw=[d,((-d[0])%N,(-d[1])%N),((2*d[0])%N,(2*d[1])%N),((-2*d[0])%N,(-2*d[1])%N)]
    bad=set(((t[0]+ex)%N,(t[1]+ey)%N) for t in tw for ex in (-1,0,1) for ey in (-1,0,1))
    if (0,0) in bad: return 'triv'
    ea=[[] for _ in cells]
    for a in cells:
        for b in cells:
            for bb in bad:
                c=((bb[0]+2*b[0]-a[0])%N,(bb[1]+2*b[1]-a[1])%N)
                t=(idx[a],idx[b],idx[c]); ea[max(t)].append(t)
    col=[-1]*len(cells); t0=time.time()
    def rec(i,mx):
        if time.time()-t0>tl: raise TimeoutError
        if i==len(cells): return True
        for c in range(min(K,mx+2)):
            col[i]=c
            if all(not(col[x]==c and col[y]==c and col[z]==c) for x,y,z in ea[i]) and rec(i+1,max(mx,c)): return True
        col[i]=-1; return False
    try: return 'SOL' if rec(0,-1) else False
    except TimeoutError: return 'timeout'
out=[]
for d in [(N//3,0),(N//3,N//3),(N//3,2*N//3),(N//2,N//3),(1,N//3),(2,N//3),(N//4,N//3)]:
    out.append((d,solve(d)))
print(N,K,out)
