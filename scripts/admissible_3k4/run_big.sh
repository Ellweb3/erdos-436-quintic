#!/bin/sh
# primes 131..509, 60 s each
for p in $(python3 -c "print(' '.join(str(n) for n in range(131,510) if all(n%d for d in range(2,int(n**.5)+1))))"); do
  timeout 60 ./maxadm_big $p || echo "p=$p timeout"
done
