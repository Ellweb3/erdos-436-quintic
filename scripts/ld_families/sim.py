"""Monte Carlo of full LD(p,s) processes vs the exact run probability, plus dilation-axiom checks.
X_n = c(theta + n alpha + C(u * ell(a+n))) + U,  c = cell colouring of T at resolution N (classes = lists
of cells), C : units mod p^s -> (1/N)Z.  Exact P(run) = sum_Delta P(Delta) N_c(Delta), N_c exact for cells:
 N_c(t/N) = sum_j N^-2 sum_{a,b in A_j} (1/4[2b-a+t-1 in A_j] + 1/2[2b-a+t in A_j] + 1/4[2b-a+t+1 in A_j]).
usage: python3 sim.py   (runs the configured cases)"""
import random, math
from fractions import Fraction as Fr
from collections import Counter
from twist import twistset, units
L=14
def ell(x,p,s):
    while x%p==0: x//=p
    return x%(p**s)
def exact_run(p,s,C,N,classes):
    P=twistset(p,s,C,N); tot=Fr(0)
    for t,pr in P.items():
        Nc=Fr(0)
        for A in classes:
            S=set(A)
            for a in A:
                for b in A:
                    r=2*b-a+t
                    Nc+=Fr(1,4)*((r-1)%N in S)+Fr(1,2)*(r%N in S)+Fr(1,4)*((r+1)%N in S)
        tot+=pr*Nc/N**2
    return tot
def make_colour(N,classes):
    col=[0]*N
    for j,A in enumerate(classes):
        for a in A: col[a]=j
    return col
def sample(p,s,C,N,col,k,W,rng):
    P=p**L; U=units(p,s)
    while True:
        a=rng.randrange(P)
        if all((a+n)%P for n in range(W)): break
    th=rng.random(); al=rng.random(); u=rng.choice(U); sh=rng.randrange(k)
    return a,th,al,u,sh
def X(p,s,C,N,col,k,a,th,al,u,sh,n):
    q=p**s; P=p**L; z=(th+n*al+C[(u*ell((a+n)%P,p,s))%q]/N)%1.0
    return (col[int(z*N)%N]+sh)%k
def mc_run(p,s,C,N,col,k,M,rng):
    hits=0
    for _ in range(M):
        a,th,al,u,sh=sample(p,s,C,N,col,k,3,rng)
        x=[X(p,s,C,N,col,k,a,th,al,u,sh,n) for n in range(3)]
        hits+= x[0]==x[1]==x[2]
    return hits/M
def tv_dilation(p,s,C,N,col,k,q,M,rng,W=4):
    """law of (a mod p, (X_h-X_0)_{h<W}) vs law of (a/q mod p, (X_{qh}-X_0)_h) on {q | a in the clock}"""
    P=p**L; A=Counter(); B=Counter(); nb=0
    for _ in range(M):
        a,th,al,u,sh=sample(p,s,C,N,col,k,W,rng)
        x=[X(p,s,C,N,col,k,a,th,al,u,sh,n) for n in range(W)]
        A[(a%p,tuple((t-x[0])%k for t in x))]+=1
    while nb<M:
        a,th,al,u,sh=sample(p,s,C,N,col,k,1,rng)
        if q%p==0:
            if a%p: continue
            b=a//p
        else: b=(a*pow(q,-1,P))%P
        if any((a+q*n)%P==0 for n in range(W)): continue
        x=[X(p,s,C,N,col,k,a,th,al,u,sh,q*n) for n in range(W)]
        B[(b%p,tuple((t-x[0])%k for t in x))]+=1; nb+=1
    return 0.5*sum(abs(A[z]-B[z]) for z in set(A)|set(B))/M
def tv_baseline(p,s,C,N,col,k,M,rng,W=4):
    A=Counter(); B=Counter()
    for D in (A,B):
        for _ in range(M):
            a,th,al,u,sh=sample(p,s,C,N,col,k,W,rng)
            x=[X(p,s,C,N,col,k,a,th,al,u,sh,n) for n in range(W)]
            D[(a%p,tuple((t-x[0])%k for t in x))]+=1
    return 0.5*sum(abs(A[z]-B[z]) for z in set(A)|set(B))/M
if __name__=='__main__':
    rng=random.Random(2026)
    arcs=lambda N,k:[list(range(j*N//k,(j+1)*N//k)) for j in range(k)]
    cases=[("LD(3,1) d=1/3, 5 arcs",3,1,{1:0,2:10},30,arcs(30,5),5),
           ("LD(3,1) d=1/3, 6 arcs (k=6 barrier)",3,1,{1:0,2:10},30,arcs(30,6),6),
           ("LD(5,1) C from search N=30, 5 arcs",5,1,{1:0,2:10,3:25,4:15},30,arcs(30,5),5),
           ("LD(7,1) C from search N=42, 5 arcs",7,1,{1:0,2:13,3:34,4:39,5:18,6:31},42,arcs(42,5),5),
           ("LD(3,2) C from search N=30, 5 arcs",3,2,{1:0,2:14,4:18,5:26,7:6,8:26},30,arcs(30,5),5)]
    M=200000
    for name,p,s,C,N,cl,k in cases:
        ex=exact_run(p,s,C,N,cl); col=make_colour(N,cl)
        mc=mc_run(p,s,C,N,col,k,M,rng)
        se=math.sqrt(max(mc,1e-9)*(1-mc)/M)
        print(f"{name}: exact P(run)={ex} = {float(ex):.6f}; MC({M}) = {mc:.6f} +- {se:.6f}",flush=True)
    # axiom checks (D_q), (D_p) for two of them
    for name,p,s,C,N,cl,k in [cases[2],cases[1]]:
        col=make_colour(N,cl); Mq=40000
        out=[f"baseline {tv_baseline(p,s,C,N,col,k,Mq,rng):.4f}"]
        for q in (2,3,5,7):
            out.append(f"q={q}: {tv_dilation(p,s,C,N,col,k,q,Mq,rng):.4f}")
        print(f"{name}: TV(window law, dilated law), W=4, M={Mq}: "+"; ".join(out),flush=True)
