# Monte Carlo checks (stdlib) of Example E (p=2), Example Q (p=5), LD(3,1) with k=7 and k=5 arcs.
import random, math, sys
from collections import Counter
R=random.Random(12345)
L=30  # p-adic precision (digits)
def lead(x,p):
    if x==0: return None
    while x%p==0: x//=p
    return x%p
def make(model):
    # returns (p, k, sampler) ; sampler(R) -> (a_int, phi function n->torus offset, theta, alpha)
    if model=='E':
        p,k=2,5
        def phi(x,aux): return -0.25*((x)%2)
        aux=lambda: None
    elif model=='Q':
        p,k=5,5
        def phi(x,u): return (u*x*(x-1)%5)/5.0
        aux=lambda: R.choice((1,4))
    elif model.startswith('LD'):
        p=3; k=int(model[2:])
        def phi(x,e): return (e/3.0) if lead(x,3)==2 else 0.0
        aux=lambda: R.choice((1,-1))
    return p,k,phi,aux
def sample(model,M):
    p,k,phi,aux=make(model); P=p**L; out=[]
    for _ in range(M):
        a=R.randrange(P); th=R.random(); al=R.random(); w=aux()
        out.append((a,th,al,w))
    return p,k,phi,out
def colour(k,th,al,phi,a,n,w):
    return int(k*((th+n*al+phi(a+n,w))%1.0))%k
def run_prob(model,M=200000):
    p,k,phi,S=sample(model,M); c=0
    for a,th,al,w in S:
        x=[colour(k,th,al,phi,a,n,w) for n in range(3)]
        c+= x[0]==x[1]==x[2]
    return c/M
def v(m,p):
    e=0
    while m%p==0: m//=p; e+=1
    return e
def aligned(model,m,M=200000):
    p,k,phi,S=sample(model,M); c=0; P=p**L
    pv=p**v(m,p)
    for a,th,al,w in S:
        if a%pv: continue
        x=[colour(k,th,al,phi,a,m*n,w) for n in range(3)]
        c+= x[0]==x[1]==x[2]
    return c/M
def law_check(model,q,M=150000,W=4):
    # compare law of (a mod p^2, colour differences of window) for original vs dilated-by-q (conditioned on a in qZ_p)
    p,k,phi,S=sample(model,M); P=p**L
    A=Counter(); B=Counter(); nb=0
    pv=p**v(q,p)
    for a,th,al,w in S:
        x=[colour(k,th,al,phi,a,n,w) for n in range(W)]
        A[(a%(p*p),tuple((t-x[0])%k for t in x))]+=1
    for a,th,al,w in S:
        if a%pv: continue
        b=(a//q) if q%p==0 else (a*pow(q,-1,P))%P
        x=[colour(k,th,al,phi,a,q*n,w) for n in range(W)]
        B[(b%(p*p),tuple((t-x[0])%k for t in x))]+=1; nb+=1
    keys=set(A)|set(B)
    tv=0.5*sum(abs(A[z]/M-B[z]/nb) for z in keys)
    return round(tv,4), nb
if __name__=='__main__':
    for model in ['E','Q','LD7','LD5']:
        print(model,'P(run)=',run_prob(model,100000),flush=True)
    print('E aligned step2:',aligned('E',2,100000),' (exact 1/20=0.05)')
    print('E aligned step3:',aligned('E',3,100000),' (exact 0)')
    print('Q aligned step5:',aligned('Q',5,100000),' (exact 1/50=0.02)')
    print('Q aligned step2:',aligned('Q',2,100000),' (exact 0)')
    print('LD7 aligned step3,9:',aligned('LD7',3,100000),aligned('LD7',9,100000),' (exact 0)')
    for model,qs in [('E',[3,5,2]),('Q',[2,3,7,5]),('LD7',[2,3,5,7])]:
        for q in qs:
            print(model,'q=',q,'TV(law window4 + a mod p^2)=',law_check(model,q,60000),flush=True)
