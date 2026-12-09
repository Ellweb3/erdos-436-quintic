from sim import *
def law_check2(model,q,M,W=3,base=False):
    p,k,phi,S=sample(model,M); _,_,_,S2=sample(model,M*(p if (q%p==0) else 1)); P=p**L
    A=Counter(); B=Counter(); nb=0; pv=p**v(q,p)
    for a,th,al,w in S:
        x=[colour(k,th,al,phi,a,n,w) for n in range(W)]
        A[(a%p,tuple((t-x[0])%k for t in x))]+=1
    for a,th,al,w in S2:
        if base:
            x=[colour(k,th,al,phi,a,n,w) for n in range(W)]; b=a
        else:
            if a%pv: continue
            b=(a//q) if q%p==0 else (a*pow(q,-1,P))%P
            x=[colour(k,th,al,phi,a,q*n,w) for n in range(W)]
        B[(b%p,tuple((t-x[0])%k for t in x))]+=1; nb+=1
    keys=set(A)|set(B)
    return round(0.5*sum(abs(A[z]/M-B[z]/nb) for z in keys),4), nb
for model,qs in [('LD7',[2,3,5,7,9]),('Q',[2,3,7,5]),('E',[3,2])]:
    print(model,'baseline',law_check2(model,1,60000,base=True),flush=True)
    for q in qs: print(model,q,law_check2(model,q,60000),flush=True)
