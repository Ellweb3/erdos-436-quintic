import math, subprocess
for p in [7,11,13,17,19,23,29,31,37,41,43,47,53]:
    for k in range(3, p//3+2):
        if 6*k <= p+3 and abs(k - p/5) > 1.01: continue
        n = math.comb(p-2, k-2)
        if n > 3e7: continue
        out = subprocess.run(["./zp_check", str(p), str(k)], capture_output=True, text=True).stdout.strip()
        print(out, flush=True)
