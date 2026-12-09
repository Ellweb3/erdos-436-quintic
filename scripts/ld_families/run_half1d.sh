#!/bin/sh
# 1-D half-twist alpha for N=5..LIMIT, split over 8 processes (W=2: N<=128; W=4 beyond)
cd "$(dirname "$0")"
for k in 0 1 2 3 4 5 6 7; do
  ( N=$((5+k)); while [ $N -le ${1:-128} ]; do
      if [ $N -le 128 ]; then ./alpha2 1 $N half; else ./alpha 1 $N half; fi
      N=$((N+8)); done ) > half1d_$k.out &
done
wait
cat half1d_*.out | sort -t= -k3 -n > RESULTS_half1d.txt; rm half1d_*.out
