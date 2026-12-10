#!/bin/bash
# Long sweeps (no per-case timeout), low priority. Output appended to scripts/rust_port/RESULTS_long_*.txt
cd "$(dirname "$0")/../.."
R=target/release; O=scripts/rust_port
export ADM_PAR_DEPTH=${ADM_PAR_DEPTH:-4}   # deeper parallel split: tail of large p is otherwise single-threaded
primes(){ python3 -c "import sys;a,b=map(int,sys.argv[1:]);print(*[p for p in range(a,b+1) if p>1 and all(p%d for d in range(2,int(p**.5)+1))])" $1 $2; }
{ echo "# maxadm_big mode 0 (T={+-1,+-2}), from p=${START0:-223}, ADM_PAR_DEPTH=$ADM_PAR_DEPTH, $(date)"; for p in $(primes ${START0:-223} 307); do $R/maxadm_big $p; done; } >> $O/RESULTS_long_maxadm_mode0.txt
{ echo "# maxadm_big mode 1 (T={1,2}), from p=179, $(date)"; for p in $(primes 179 263); do $R/maxadm_big $p 1; done; } >> $O/RESULTS_long_maxadm_mode1.txt
{ echo "# cells alpha (4-twist Problem B, slack), from N=261, $(date)"; $R/cells alpha 261 330; } >> $O/RESULTS_long_cells.txt
