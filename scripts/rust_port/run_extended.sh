#!/bin/bash
# Extended runs with the Rust ports (all cores). Appends to scripts/rust_port/RESULTS_extended.txt.
# usage: scripts/rust_port/run_extended.sh [per-run timeout seconds, default 300]
cd "$(dirname "$0")/../.."
TL=${1:-300}; R=target/release; OUT=scripts/rust_port/RESULTS_extended.txt
primes(){ python3 -c "print(' '.join(str(n) for n in range($1,$2) if all(n%d for d in range(2,int(n**.5)+1))))"; }
now(){ python3 -c 'import time;print(time.time())'; }
sweep(){ # label mode first_prime
  echo "## $(date +%F) maxadm_big (Rust, $(sysctl -n hw.ncpu) threads), $1; primes >= $3; per-run timeout ${TL}s" >> $OUT
  for p in $(primes $3 1000); do
    t0=$(now); line=$(timeout $TL $R/maxadm_big $p $2); rc=$?
    if [ $rc -ne 0 ]; then echo "p=$p timeout (${TL}s)" >> $OUT; break; fi
    echo "$line  wall=$(echo "$(now)-$t0" | bc | cut -c1-6)s" >> $OUT
  done
}
sweep "MODE 0 = four twists T={+-1,+-2}" 0 163
sweep "MODE 1 = two twists T={1,2} (maxadm mode 1)" 1 127
