#!/usr/bin/env python3
"""Balanced 5-colourings of Z/N1 x Z/N2 with every class admissible at a common shift delta.
usage: colour5.py N1 N2 slack|noslack two|four [timeout]
Also prints the exact single-class alpha per delta (needed: alpha >= cells/5 for a colouring)."""
import sys, time, multiprocessing as mp, importlib.util, os
spec = importlib.util.spec_from_file_location("gs", os.path.join(os.path.dirname(os.path.abspath(__file__)), "gridsat_lib.py"))
gs = importlib.util.module_from_spec(spec); spec.loader.exec_module(gs)

def job(a):
    N1, N2, dx, dy, slack, four, to = a
    R = gs.forbidden(N1, N2, gs.twists(dx, dy, N1, N2, four), slack)
    al = gs.alpha_exact(N1, N2, R)
    if al < N1*N2//5: return dx, dy, al, 'UNSAT(alpha<cells/5)', None
    st, col = gs.solve_colour_to(N1, N2, R, to)
    return dx, dy, al, st, col

if __name__ == '__main__':
    N1, N2 = int(sys.argv[1]), int(sys.argv[2]); slack = sys.argv[3] == 'slack'; four = sys.argv[4] == 'four'
    to = float(sys.argv[5]) if len(sys.argv) > 5 else 120
    ds = [(dx, dy) for dx in range(N1//2+1) for dy in range(N2//2+1) if (dx, dy) != (0, 0)]
    cnt = {}; amax = 0; t0 = time.time()
    with mp.Pool(10) as p:
        for dx, dy, al, st, col in p.imap_unordered(job, [(N1, N2, dx, dy, slack, four, to) for dx, dy in ds]):
            key = st.split('(')[0]; cnt[key] = cnt.get(key, 0)+1; amax = max(amax, al)
            if st.startswith('SAT') or st == 'TIMEOUT':
                print(f"  {N1}x{N2} {sys.argv[3]} {sys.argv[4]} d=({dx},{dy}) alpha={al} colour5={st}" + (f" rows={[col[r*N2:(r+1)*N2] for r in range(N1)]}" if col else ''), flush=True)
    print(f"{N1}x{N2} {sys.argv[3]} {sys.argv[4]}-twist: max single alpha={amax} (cells/5={N1*N2/5:.1f}); colour5 over {len(ds)} shifts: {cnt} wall={time.time()-t0:.0f}s", flush=True)
