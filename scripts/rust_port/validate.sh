#!/bin/bash
# Bit-for-bit validation of the Rust ports (search/) against the C reference programs.
# Outputs are compared after stripping the " t=...s" timing field (C prints single-thread CPU
# time, Rust prints wall time). Usage: scripts/rust_port/validate.sh [quick|full]
set -u
cd "$(dirname "$0")/../.."
MODE=${1:-quick}
CB=$(mktemp -d)
S=scripts; R=target/release
cc -O3 -o $CB/cells $S/problem_b/cells.c
cc -O3 -DW=10 -o $CB/cells2d $S/problem_b/cells2d.c
cc -O3 -DW=4 -o $CB/alpha $S/ld_families/alpha.c
for f in maxadm maxadm_big wcover enum_near; do cc -O3 -o $CB/$f $S/admissible_3k4/$f.c; done
cc -O3 -o $CB/zp_check $S/freiman_circle/zp_check.c
cc -O3 -o $CB/enum_max $S/conjecture_b_prime/enum_max.c
now(){ python3 -c 'import time;print(time.time())'; }
FAIL=0
cmp(){ # cmp prog args...
  local t0 t1 t2
  t0=$(now); "$CB/$1" "${@:2}" | sed -E 's/ t=[0-9.]+s//' > $CB/c.out; t1=$(now)
  "$R/$1" "${@:2}" | sed -E 's/ t=[0-9.]+s//' > $CB/r.out; t2=$(now)
  if diff -q $CB/c.out $CB/r.out >/dev/null; then st=identical; else st=DIFF; FAIL=1; diff $CB/c.out $CB/r.out | head -5; fi
  printf "%-10s %-34s %4d lines  C %8.2fs  Rust %7.2fs  %s\n" "$1" "${*:2}" "$(wc -l < $CB/c.out)" \
    "$(echo "$t1-$t0" | bc)" "$(echo "$t2-$t1" | bc)" "$st"
}
if [ "$MODE" = quick ]; then
  cmp cells alpha 5 60; cmp cells col 20; cmp cells2d 6 6; cmp cells2d 1 40
  cmp alpha 1 40 halfall; cmp alpha 6 6 half; cmp alpha 1 30 list 0 3 0 7
  cmp maxadm 31 0 3; cmp maxadm 61 0; cmp maxadm 61 1 8; cmp maxadm_big 101
  cmp wcover 61 8; cmp enum_near 41 5; cmp zp_check 23 5
  cmp enum_max 12 48; cmp enum_max 12 48 1
else
  # problem_b/cells.c, cells2d.c
  cmp cells alpha 5 127
  for n in 20 25 30 35 40; do cmp cells col $n 5; done
  for n in 128 135 150; do cmp cells2d 1 $n; done
  for g in "5 5" "6 6" "8 8" "5 10" "10 10" "11 11" "12 12" "13 13" "12 18" "14 14" "10 15" "10 24" "15 15" "16 16" "6 42" "8 32" "17 17"; do cmp cells2d $g; done
  # ld_families/alpha.c
  for n in $(seq 5 100); do cmp alpha 1 $n half; done
  cmp alpha 1 60 halfall; cmp alpha 1 130 half
  for g in "5 5" "6 6" "8 8" "5 10" "10 10" "11 11" "6 18"; do cmp alpha $g half; done
  cmp alpha 7 7 list 1 2 2 4 3 0; cmp alpha 1 97 list 0 5 0 10 0 17
  # admissible_3k4
  for p in 11 13 17 19 23 29 31 37 41 43 47 53 59 61 67 71 73 79 83 89 97 101 103 107 109 113 127; do cmp maxadm $p 0; done
  for p in 11 13 17 19 23 29 31 37 41 43 47 53 59 61 67 71 73 79 83 89 97 101 103 107 109 113; do cmp maxadm $p 1; done
  for p in 11 13 17 19 23 29 31; do cmp maxadm $p 0 1; cmp maxadm $p 1 1; done
  cmp maxadm 61 0 8; cmp maxadm 71 0 10; cmp maxadm 67 1 9
  for p in 101 131 137 139 149 151 157; do cmp maxadm_big $p; done
  cmp wcover 61 8; cmp wcover 79 8; cmp wcover 89 9
  cmp enum_near 61 8; cmp enum_near 67 9; cmp enum_near 71 10
  # conjecture_b_prime/enum_max.c
  cmp enum_max 12 127; cmp enum_max 12 90 1
  # freiman_circle (the run_zp.py parameter list)
  for pk in $(python3 -c "
import math
for p in [7,11,13,17,19,23,29,31,37,41,43,47,53]:
  for k in range(3,p//3+2):
    if 6*k<=p+3 and abs(k-p/5)>1.01: continue
    if math.comb(p-2,k-2)>3e7: continue
    print(f'{p}:{k}')"); do cmp zp_check ${pk%:*} ${pk#*:}; done
fi
rm -rf $CB
[ $FAIL = 0 ] && echo "ALL IDENTICAL" || { echo "SOME OUTPUTS DIFFER"; exit 1; }
