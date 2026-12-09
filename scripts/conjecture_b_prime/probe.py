"""Probe candidate inequalities on admissible cell sets E in Z/N (cells [a/N,(a+1)/N), d = delta/N).
For a cell set the continuous sets are unions of cells:
  E+E  -> cells E+E+{0,1};   G = 2E -> cells 2E+{0,1};   G+S -> cells 2E+{0,1}+{+-delta,+-2delta}.
Admissible: no a,b,c in E with a+c-2b in {+-delta,+-2delta}+{-1,0,1}  (docs/problem_b.md, Thm B).
usage: python3 probe.py Nmin Nmax trials seed"""
import random, sys

def forb(N, de):
    return {(s + e) % N for s in (de, -de, 2 * de, -2 * de) for e in (-1, 0, 1)}

def admissible_add(E, v, N, R):
    # check all triples involving v
    Es = E + [v]
    for x in Es:
        for y in Es:
            for w in (v,):
                pass
    S = set(Es)
    for a in Es:
        for b in Es:
            if v not in (a, b):
                # v as the outer slot: v + a - 2b ; v as middle: a + b - 2v ; a=b allowed via loops
                pass
    for a in Es:
        for b in Es:
            if (v + a - 2 * b) % N in R: return False      # v outer, a outer, b middle
            if (a + b - 2 * v) % N in R: return False      # v middle
    return True

def greedy(N, de, rng):
    R = forb(N, de)
    if 0 in R: return []
    order = list(range(N)); rng.shuffle(order)
    E = []
    for v in order:
        if admissible_add(E, v, N, R): E.append(v)
    return E

def stats(E, N, de):
    S = (de, -de, 2 * de, -2 * de)
    EE = {(a + b + t) % N for a in E for b in E for t in (0, 1)}
    G = {(2 * a + t) % N for a in E for t in (0, 1)}
    GS = {(g + s) % N for g in G for s in S}
    return len(E), len(EE), len(G), len(GS)

if __name__ == "__main__":
    Nmin, Nmax, T, seed = map(int, sys.argv[1:5])
    rng = random.Random(seed)
    worst = None
    for N in range(Nmin, Nmax + 1):
        for de in range(1, N // 2 + 1):
            for _ in range(T):
                E = greedy(N, de, rng)
                if not E: continue
                e, ee, g, gs = stats(E, N, de)
                r = gs - 4 * e
                assert ee + (g + 0) <= N  # sanity: G subset of E+E cells
                if worst is None or r < worst[0]:
                    worst = (r, N, de, sorted(E), e, ee, g, gs)
                    print("new min |G+S|-4|E| =", r, "N", N, "delta", de, "|E|", e, "|E+E|", ee, "|G|", g, "|G+S|", gs, "E", sorted(E), flush=True)
