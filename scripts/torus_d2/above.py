#!/usr/bin/env python3
"""For every shift delta (quarter) of Z/N1 x Z/N2, test by SAT whether an admissible cell set
(slack {-1,0,1}^2, twists {d,2d}) of size floor(cells/6)+1 exists. Parallel over delta.
usage: above.py N1 N2 [timeout_per_delta_s]"""
import sys, time, multiprocessing as mp, threading
sys.argv_saved = list(sys.argv)
import importlib.util, os
spec = importlib.util.spec_from_file_location("gs", os.path.join(os.path.dirname(os.path.abspath(__file__)), "gridsat_lib.py"))
gs = importlib.util.module_from_spec(spec); spec.loader.exec_module(gs)

def job(args):
    N1, N2, dx, dy, k, to = args
    R = gs.forbidden(N1, N2, gs.twists(dx, dy, N1, N2, False), True)
    t = time.time()
    res = gs.solve_single_to(N1, N2, R, k, to)
    return (dx, dy, res, time.time()-t)

if __name__ == '__main__':
    N1, N2 = int(sys.argv[1]), int(sys.argv[2]); to = float(sys.argv[3]) if len(sys.argv) > 3 else 120
    n = N1*N2; k = n//6 + 1
    ds = [(dx, dy) for dx in range(N1//2+1) for dy in range(N2//2+1) if (dx, dy) != (0, 0)]
    t0 = time.time(); cnt = {}
    with mp.Pool(10) as pool:
        for dx, dy, res, dt in pool.imap_unordered(job, [(N1, N2, dx, dy, k, to) for dx, dy in ds]):
            cnt[res] = cnt.get(res, 0)+1
            if res != 'UNSAT': print(f"  {N1}x{N2} d=({dx},{dy}) |A|>={k}: {res} ({dt:.1f}s)", flush=True)
    print(f"{N1}x{N2} cells={n} test |A|>={k} (>cells/6) over {len(ds)} shifts: {cnt}  wall={time.time()-t0:.0f}s", flush=True)
