#!/usr/bin/env python3
# Escape a greedy local optimum by depth-2 moves: relabel a prime factor of the current run (A),
# then relabel a prime factor of the new run (B); accept if the first run moves beyond the current record.
import os, subprocess, re, sys, json, time, itertools
D=os.path.dirname(os.path.abspath(__file__)); B=os.path.join(D,'..','target','release','firsttrip')
SF=os.path.join(D,'..','runs','greedy_state.json'); K=5; CAP=float(sys.argv[1]) if len(sys.argv)>1 else 2e10
BUDGET=float(sys.argv[2]) if len(sys.argv)>2 else 3*3600; t0=time.time()
st=json.load(open(SF)); lab={int(p):v for p,v in st['lab'].items()}
def ev(lab):
    s=','.join(f'{p}:{v}' for p,v in sorted(lab.items()))
    out=subprocess.run([B,f'k={K}','m=3',f'lab={s}',f'max={CAP:.0f}','seg=2e7'],capture_output=True,text=True).stdout
    m=re.search(r'first run at r=(\d+)',out); return int(m.group(1)) if m else None
def fac(n):
    f={};d=2
    while d*d<=n:
        while n%d==0: f[d]=f.get(d,0)+1; n//=d
        d+=1 if d==2 else 2
    if n>1: f[n]=f.get(n,0)+1
    return f
def moves(r):
    ps=[]
    for n in range(r,r+3):
        for p,e in fac(n).items():
            if e%K and p not in ps: ps.append(p)
    return ps
cur=st['first']; print('start',cur,flush=True)
improved=True
while improved and time.time()-t0<BUDGET:
    improved=False
    for a in moves(cur):
        olda=lab.get(a,1)
        for va in range(K):
            if va==olda: continue
            lab[a]=va; r1=ev(lab)
            if r1 is None or r1>cur:
                print(time.strftime('%H:%M:%S'),'single',a,va,r1,flush=True); cur=r1; improved=True; break
            for b in moves(r1):
                oldb=lab.get(b,1)
                for vb in range(K):
                    if vb==oldb: continue
                    lab[b]=vb; r2=ev(lab)
                    if r2 is None or r2>cur:
                        print(time.strftime('%H:%M:%S'),f'pair {a}:{olda}->{va} {b}:{oldb}->{vb}: {cur} -> {r2}',flush=True)
                        cur=r2; improved=True; break
                    lab[b]=oldb
                if improved or time.time()-t0>BUDGET: break
            if improved: break
            lab[a]=olda
            if time.time()-t0>BUDGET: break
        if improved:
            json.dump({'lab':lab,'first':cur,'tabu':[]},open(SF,'w')); break
print('end',cur,'elapsed',int(time.time()-t0),'labels',sorted((p,v) for p,v in lab.items() if v!=1),flush=True)
