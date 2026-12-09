#!/usr/bin/env python3
import os
# First-improvement greedy: move the first run of 3 zero labels further by relabeling a prime factor of a member.
import subprocess, re, sys, json, time, random
B=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','target','release','firsttrip')
K=5; M=3; CAP=float(sys.argv[1]) if len(sys.argv)>1 else 1e11
state_file=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','runs','greedy_state.json')
try: st=json.load(open(state_file)); lab={int(p):v for p,v in st['lab'].items()}; tabu=set(st.get('tabu',[]))
except Exception: lab={p:0 for p in [2,5,7,11,13,17,23]}; tabu=set()
def ev(lab):
    s=','.join(f'{p}:{v}' for p,v in sorted(lab.items()))
    out=subprocess.run([B,f'k={K}',f'm={M}',f'lab={s}',f'max={CAP:.0f}','seg=2e7'],capture_output=True,text=True).stdout
    mm=re.search(r'first run at r=(\d+)',out); return int(mm.group(1)) if mm else None
def fac(n):
    f={};d=2
    while d*d<=n:
        while n%d==0: f[d]=f.get(d,0)+1; n//=d
        d+=1 if d==2 else 2
    if n>1: f[n]=f.get(n,0)+1
    return f
cur=ev(lab); print('start',cur,flush=True)
while cur is not None:
    cands=[]
    for n in range(cur,cur+M):
        for p,e in fac(n).items():
            if e%K and p not in cands and p not in tabu: cands.append(p)
    random.shuffle(cands)
    moved=False
    for p in cands:
        old=lab.get(p,1)
        for v in range(K):
            if v==old: continue
            lab[p]=v; r=ev(lab)
            if r is None or r>cur:
                print(time.strftime('%H:%M:%S'),f'{p}:{old}->{v}  first run {cur} -> {r}',flush=True)
                cur=r; moved=True; break
            lab[p]=old
        if moved: break
    if not moved: print('local optimum at',cur,flush=True); break
    json.dump({'lab':lab,'first':cur,'tabu':list(tabu)},open(state_file,'w'))
print('final',cur,'labels',sorted((p,v) for p,v in lab.items() if v!=1))
