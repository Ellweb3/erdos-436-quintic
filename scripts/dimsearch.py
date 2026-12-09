#!/usr/bin/env python3
import os
# "d-dimensional synchronization": primes outside Z get label L[p mod M]; search all L on residues coprime to M.
import subprocess, re, itertools, sys, math, time
from concurrent.futures import ThreadPoolExecutor
B=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','target','release','firsttrip')
Z='2,5,7,11,13,17,23'; CAP=sys.argv[1] if len(sys.argv)>1 else '1.2e9'
def ev(M,tab):
    out=subprocess.run([B,'k=5','m=3',f'zero={Z}',f'modlab={M}:'+','.join(map(str,tab)),f'max={CAP}','seg=2e7','threads=2'],capture_output=True,text=True).stdout
    m=re.search(r'r=(\d+)',out); return int(m.group(1)) if m else float('inf')
MS=[int(x) for x in sys.argv[2].split(',')] if len(sys.argv)>2 else [3,4,8,12,5]
for M in MS:
    res=[r for r in range(M) if math.gcd(r,M)==1]
    t0=time.time()
    jobs=[]
    for L in itertools.product(range(5),repeat=len(res)):
        if L[0]>1: continue  # symmetry: scale by unit so first label in {0,1}
        tab=[1]*M
        for r,v in zip(res,L): tab[r]=v
        jobs.append((tab,L))
    with ThreadPoolExecutor(5) as ex:
        best=list(ex.map(lambda j:(ev(M,j[0]),j[1]),jobs))
    best.sort(key=lambda x:-x[0])
    print(f'M={M} residues={res} combos={len(best)} {time.time()-t0:.0f}s top:',flush=True)
    for r,L in best[:5]: print('   ',r,dict(zip(res,L)),flush=True)
