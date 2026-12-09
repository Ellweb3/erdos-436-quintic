#!/usr/bin/env python3
"""Cross-check gridsat.py (SAT, slack, T={d,2d}) against the validated branch-and-bound ../ld_families/alpha."""
import re, subprocess, sys, os
here = os.path.dirname(os.path.abspath(__file__))
for N1, N2 in [(5,5),(6,6),(4,9),(6,8),(8,8),(6,10),(9,9),(7,10)]:
    bb = subprocess.run([f"{here}/../ld_families/alpha", str(N1), str(N2), "halfall"], capture_output=True, text=True).stdout
    bb = {(int(a), int(b)): int(c) for a, b, c in re.findall(r"d=\((\d+),(\d+)\) alpha=(\d+)", bb)}
    sat = subprocess.run([sys.executable, f"{here}/gridsat.py", "single", str(N1), str(N2)], capture_output=True, text=True).stdout
    sat = {(int(a), int(b)): int(c) for a, b, c in re.findall(r"d=\((\d+),(\d+)\) alpha=(\d+)", sat)}
    mm = [(d, v, bb.get(d)) for d, v in sat.items() if bb.get(d) != v]
    print(f"{N1}x{N2}: compared {len(sat)} shifts (quarter), mismatches {len(mm)} {mm[:3]}", flush=True)
