#!/usr/bin/env python3
# Reproduces the interval table of Section 7: base labelling (zeros on 2,...,23, all other primes 1),
# then every prime in [A,B] gets label L. Prints the first run. Needs `cargo build --release`.
import os, subprocess, sys
B = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'target', 'release', 'firsttrip')
ROWS = [(1000,1100),(1000,1500),(1000,3000),(10**4,12000),(10**4,30000),(10**5,105000)]
def primes(a, b):
    s = bytearray([1])*(b+1); s[0]=s[1]=0
    for i in range(2, int(b**.5)+1):
        if s[i]: s[i*i::i] = bytearray(len(s[i*i::i]))
    return [p for p in range(a, b+1) if s[p]]
rows = [tuple(map(int, a.split(','))) for a in sys.argv[1:]] or ROWS
for a, b in rows:
    ps = primes(a, b)
    for L in (2, 0):
        lab = ','.join(f'{p}:{L}' for p in ps)
        out = subprocess.run([B, 'k=5', 'm=3', 'zero=2,5,7,11,13,17,23', f'lab={lab}', 'max=1.2e9', 'seg=2e7'],
                             capture_output=True, text=True).stdout.strip().splitlines()[-1]
        print(f'[{a},{b}] sum1/p={sum(1/p for p in ps):.3f} label {L}: {out.split(": ")[-1]}', flush=True)
