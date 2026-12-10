"""Exhaustive sanity check of Lemma P (docs/ld_star_pairs/route_3k4.md) for small primes.

Enumerates A in [0, lA), B in t + [0, lB) (difference 1; every common-difference
configuration is affinely equivalent to one of these, and the four patterns are
affine-invariant), with at most H holes in each hull, keeps those with
  0 not in (A+B)-2A, (A+B)-2B, (A+A)-2B, (B+B)-2A   (mod p)
and with r := |A+B| - |A| - |B| (in Z/p) satisfying min(|A|,|B|) >= 2r+5,
and checks 3(|A|+|B|) <= p+3.  Also reports the max of |A|+|B| over such pairs.
"""
import itertools, sys

def subsets_with_holes(l, H):
    # subsets of [0,l) containing 0 and l-1, with at most H holes
    inner = list(range(1, l - 1))
    for h in range(0, min(H, len(inner)) + 1):
        for holes in itertools.combinations(inner, h):
            s = set(range(l)) - set(holes)
            yield s

def check(p, H):
    best = 0; viol = 0; n = 0
    for lA in range(1, p // 2 + 1):
        for lB in range(1, lA + 1):
            As = list(subsets_with_holes(lA, H))
            for t in range(p):
                Bs = [frozenset((t + x) % p for x in s) for s in subsets_with_holes(lB, H)]
                for A in As:
                    twoA = {(2 * a) % p for a in A}
                    AA = {(x + y) % p for x in A for y in A}
                    for B in Bs:
                        twoB = {(2 * b) % p for b in B}
                        if twoA & twoB:
                            continue
                        AB = {(x + y) % p for x in A for y in B}
                        if AB & twoA or AB & twoB or AA & twoB:
                            continue
                        BB = {(x + y) % p for x in B for y in B}
                        if BB & twoA:
                            continue
                        r = len(AB) - len(A) - len(B)
                        if min(len(A), len(B)) < 2 * r + 5:
                            continue
                        n += 1
                        best = max(best, len(A) + len(B))
                        if 3 * (len(A) + len(B)) > p + 3:
                            viol += 1
                            print('VIOLATION', p, sorted(A), sorted(B))
    return n, best, viol

if __name__ == '__main__':
    H = int(sys.argv[1]) if len(sys.argv) > 1 else 2
    for p in [11, 13, 17, 19, 23, 29, 31]:
        n, best, viol = check(p, H)
        print(f'p={p} H={H}: pairs in range={n}, max |A|+|B|={best}, bound (p+3)/3={(p+3)/3:.2f}, violations={viol}', flush=True)
