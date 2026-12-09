#!/bin/bash
# reproduces RESULTS_above_slack.txt and RESULTS_colour5.txt (PY = python with python-sat)
PY=${PY:-python3}
for g in "12 12" "16 16" "14 14" "12 18" "18 18" "10 30"; do $PY above.py $g 240; done > RESULTS_above_slack.txt 2>&1
for g in "5 6" "10 6" "15 6" "10 10" "10 12" "15 12" "20 6"; do
  for m in "noslack two" "noslack four" "slack two" "slack four"; do $PY colour5.py $g $m 120; done
done > RESULTS_colour5.txt 2>&1
