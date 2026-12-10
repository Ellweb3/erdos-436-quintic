#!/bin/bash
# reproduces RESULTS_ldstar_<section>.txt (PY = python with python-sat).  usage: run_ldstar.sh 1|2|3
PY=${PY:-python3}
cd "$(dirname "$0")"
case "$1" in
1)
echo "## P2 (asymmetric pair, patterns 112,212) -- k=5"
for n in 10 20 30 40; do timeout 900 $PY ldstar_sat.py 3 1 $n --pats 112,212; done
echo "## LD*(3,1): all six non-constant patterns -- k=5 (sanity: k=6 SAT)"
timeout 900 $PY ldstar_sat.py 3 1 30 --k 6
for n in 10 15 20 25 30 35 40 45 50 55 60 70 80; do timeout 900 $PY ldstar_sat.py 3 1 $n; done
echo "## LD*(3,1) on 2-D grids"
for g in "5 10" "10 10" "6 10" "10 15" "12 10" "10 20"; do timeout 900 $PY ldstar_sat.py 3 1 $g; done
;;
2)
echo "## LD*(3,1,m) valuation classes"
for m in 2 3; do for n in 10 20 30 40; do timeout 900 $PY ldstar_sat.py 3 1 $n --m $m; done; done
echo "## LD*(3,2)"
for n in 10 20 30 40; do timeout 900 $PY ldstar_sat.py 3 2 $n; done
;;
3)
echo "## LD*(5,1), LD*(7,1), LD*(5,2)"
for n in 10 20 30 40; do timeout 900 $PY ldstar_sat.py 5 1 $n; done
for n in 10 20 30; do timeout 900 $PY ldstar_sat.py 7 1 $n; done
for n in 10 15; do timeout 900 $PY ldstar_sat.py 5 2 $n; done
;;
esac
