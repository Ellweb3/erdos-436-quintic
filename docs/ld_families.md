# All LD(p, s) families reduce to the two-twist Problem B

> **Review status (independent referee, 2026-12-09).** Prop 1.1, Theorem 1, Corollary 2 CORRECT; the transfer of
> `freiman_circle.md` Prop 2.5, Lemma 3.1, Lemma 4.1, Thm 4.2/4.4 to two twists {d, 2d} checked proof by proof
> (lifts work twist by twist, {2^k d, 2^{k+1} d} is again of the form {d′, 2d′}). `alpha.c` re-checked against an
> independent brute force (40 asymmetric cases, 0 mismatches); rounding lemma carries over. Note: run-freeness forces
> {d_u, 2d_u} ⊂ B_c for **every** unit u simultaneously, a stronger condition not used here. Wording: "every δ" → "max over δ".
> The heuristic "LD(3,1) is the most permissive family" is numerical only.


Scope: the families LD(p, s) of `dp_axiom.md` Theorem 4, for every prime p, every depth s, every map C : (ℤ/p^s)^× → K into any torus K = 𝕋^D, and every balanced colouring c of K. The question is whether one of them is run-free for k = 5 colours. That would answer the paper's Question (§6 of `paper/erdos436.tex`) **negatively**.

Labels:
- **PROVED**: a complete proof is given here. Results from other notes are cited by name.
- **NUMERICAL**: exact computation or Monte Carlo. Scripts are in `scripts/ld_families/`, raw output in its `RESULTS_*.txt`.
- **HEURISTIC / FALSE**: as stated.

This note has not been refereed.

---

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | Exact law of the unit-part triple (ℓ(x), ℓ(x+1), ℓ(x+2)) for every odd p and every s. Hence an exact formula for the twist set T(p, s, C) | PROVED; brute-force check for 8 pairs (p, s) |
| 2 | **Theorem 1.** For every odd p, every s, every C and every unit u, the twist set contains **d_u and 2d_u**, where d_u := C(2u) − C(u). It also contains ±e_u, where e_u := C(−u) − C(u) | PROVED; also checked by computer for 1600 random C |
| 3 | **Corollary 2.** If LD(p, s) is run-free for a colouring c, then every colour class E satisfies d, 2d ∈ B_E for the single d = C(2) − C(1). So every run-free LD family gives a solution of the **two-twist Problem B** (Problem B₂) on the same torus K. For p = 2 there are always runs (`dp_axiom.md` §7) | PROVED |
| 4 | Consequences on K = 𝕋 (any p, s, C): each class has m(E) ≤ 0.23857 and m(E ∩ (E+½)) ≥ 0.1189. **Conditionally** on the ℤ/p 3k−4 conjecture (CGG Conj. 1.2) in the density window [0.2, 0.239], **no** LD(p, s) on 𝕋 is run-free for k = 5. On any 𝕋^D: m(E) ≤ 1/4 and m(E + K[2]) ≤ 3/10 | PROVED (the results of `freiman_circle.md` and `problem_b.md` used here need only the two twists d and 2d) |
| 5 | Two-twist cell search on 𝕋: α₂(N) = ⌊N/6⌋ for **every 5 ≤ N ≤ 160** and every grid shift. So no LD(p, s) on 𝕋 has a run-free 5-colouring by cells of resolution N ≤ 160 when d ∈ (1/N)ℤ, nor of resolution N ≤ 80 for any real d | NUMERICAL (exact) |
| 6 | Two-twist search on 11 two-dimensional grids with 25 to 150 cells: α₂ ≤ cells/6 < cells/5 in every case | NUMERICAL (exact) |
| 7 | Direct searches over C for LD(3,1), LD(3,2), LD(5,1), LD(5,2), LD(7,1) at N ∈ {30, 36, 42, 60}: the best α is ⌊N/6⌋, reached only by LD(3,1) and its lifts. Families with p ≥ 5 do much worse (α ≤ N/12) | NUMERICAL (heuristic search) |
| 8 | 0 ∉ T is achievable for every odd p tried, but only if C takes at least 2, 4, 3, 4, 4, 4, 4, 5 distinct values for p = 3, 5, 7, 11, 13, 17, 19, 23 (s = 1) | NUMERICAL (exhaustive) |
| 9 | Monte Carlo of five full LD processes agrees with the exact run formula (including **1/180** for LD(3,1) with arcs). The dilation axioms hold to noise level, and LD(3,1) with 6 arcs is run-free | NUMERICAL |
| 10 | T = −T fails for generic C when p ≥ 5, so the four-twist pattern {±d, ±2d} is **not** universal. Only {d, 2d} is | NUMERICAL (300 random C per case) |

**Bottom line.**
- No run-free LD(p, s) family for k = 5 was found, and none can exist on 𝕋 unless the two-twist Problem B has a solution on 𝕋.
- That would require a set E ⊂ 𝕋 with m(E) = 1/5 > 1/6 avoiding the twists {d, 2d}. It is excluded conditionally on the 3k−4 conjecture and numerically up to resolution 160.
- The whole LD programme on 𝕋 therefore reduces to Conjecture B in its two-twist form (`dp_axiom.md` §8). LD(3,1) is not special: **every** LD family is at least as constrained as Problem B₂.
- On 𝕋^D with D ≥ 2, the question is the two-twist Problem B on 𝕋^D. It is open, with m(E) ≤ 1/4 proved and small grids searched.

---

## 1. The twist set (PROVED)

**Notation.**
- p is an odd prime, s ≥ 1, q = p^s and U = (ℤ/q)^×.
- ℓ(x) = x·p^{−v_p(x)} mod q, for x ∈ ℤ_p ∖ {0}.
- The twist at (x, u) is Δ_u(x) := C(uℓ(x)) − 2C(uℓ(x+1)) + C(uℓ(x+2)).
- By `dp_axiom.md` (3.1): P(run | a = x, u) = N_c(Δ_u(x)), so P(run) = E[N_c(Δ)].
- 𝒯 is the set of triples (ℓ(x), ℓ(x+1), ℓ(x+2)) that occur with positive Haar probability. T := {Δ_u : (a, b, c) ∈ 𝒯, u ∈ U}. The process is run-free ⇔ N_c(t) = 0 for every t ∈ T, because T is finite and each element has positive probability.

**Proposition 1.1 (exact law of the triple).** Since p ≥ 3, at most one of x, x+1, x+2 is divisible by p.
- **Type A** (x mod p ∉ {0, −1, −2}; only possible for p ≥ 5): the triple is (t, t+1, t+2) with t = x mod q. Each such t has probability 1/q.
- **Type B_j** (p | x+j, j ∈ {0, 1, 2}): write x + j = p^v y with y a unit. Then position j holds y mod q, and position i ≠ j holds (i − j) + p^v y mod q. This is a unit because |i − j| ≤ 2 < p.
  - For v ≥ s the other two entries are exactly i − j. This gives **(y, 1, 2)**, **(−1, y, 1)** and **(−2, −1, y)**, with y ∈ U free. Each has probability p^{−s}·p/(p−1)/q.
  - For 1 ≤ v < s the entries are (y, 1 + p^v y, 2 + p^v y) and its analogues. Each y has probability p^{−v}/q.
- 𝒯 is invariant under (a, b, c) ↦ (−c, −b, −a), the image of x ↦ −x−2. The second difference is symmetric under reversal, so this only relabels u ↦ −u. **T itself is not symmetric in general**: for generic C and p ≥ 5, T ≠ −T in 300 of 300 trials (row 10).
- **No triple is constant.** Type A entries are distinct. In type B the entries at positions i ≠ j differ by i − j ≢ 0. Hence 0 ∈ T is never forced by 𝒯 alone; it depends on C (see §4).

*Check (`twist.py`).* The closed form has total mass exactly 1. Its support equals the brute-force support over x mod p^{2s+2}, and the masses agree to within the unresolved mass, for (p, s) = (3,1), (3,2), (3,3), (5,1), (5,2), (7,1), (7,2), (11,1). For example |𝒯| = 6, 14, 22, 130 for (3,1), (5,1), (7,1), (5,2). For p = 3, s = 1 it reproduces the table of `dp_axiom.md` §7: T = {±d, ±2d}.

## 2. Theorem 1: {d, 2d} is always in T (PROVED)

**Theorem 1.** Let p be odd, s ≥ 1, C : U → K arbitrary and u ∈ U. Put d_u := C(2u) − C(u) and e_u := C(−u) − C(u). Then d_u, 2d_u, e_u, −e_u ∈ T, and each is attained with positive probability.

*Proof.* 2 and −1 are units because p is odd, so the type-B triples with v ≥ s and y ∈ {1, 2} or y ∈ {1, −1} are in 𝒯. Each has probability p^{1−s}/((p−1)q) > 0, and u has probability 1/|U|.
- (y, 1, 2) with y = 1: Δ_u = C(u) − 2C(u) + C(2u) = d_u.
- (y, 1, 2) with y = 2: Δ_u = C(2u) − 2C(u) + C(2u) = 2d_u.
- (−1, y, 1) with y = 1: Δ_u = C(−u) − 2C(u) + C(u) = e_u.
- (−1, y, 1) with y = −1: Δ_u = C(−u) − 2C(−u) + C(u) = −e_u. ∎

**Corollary 2.** Suppose LD(p, s) with colouring c, classes E_1, …, E_k, is run-free.
- Then N_c(d_u) = N_c(2d_u) = 0. Since N_c = Σ_j T_{E_j} (`problem_b.md` §1), every class satisfies d_u, 2d_u ∈ B_{E_j}, for every u, with the same d_u for all classes.
- In particular 2d_u ≠ 0 and d_u ≠ 0, so C(2u) ≠ C(u) and C(−u) ≠ C(u) for all u.

So a run-free LD family for k = 5 is a solution of:

> **Problem B₂ on K.** A balanced 5-colouring of K and some d ∈ K with d, 2d ∈ B_{E_j} for every class.

This has two twists instead of the four of Problem B. For p = 3, s = 1 the four twists are exactly T.

*Computer check.* For 1600 random C (8 pairs (p, s), moduli up to 10⁶+3), d_u, 2d_u, ±e_u ∈ T for every u.

## 3. What is known about Problem B₂ (PROVED from earlier notes)

Every result below was stated for, or is proved using only, the twists d and 2d. Specifically:
- Theorem A of `problem_b.md` is stated for {d, 2d}.
- `freiman_circle.md` declares in its Notation that all of its results use only d and 2d. I re-checked this for Prop. 2.5 of `conjecture_b_prime.md` (Theorem A plus lossless pull-back, valid for any single twist), Lemma 3.1, Lemma 4.1 and Theorem 4.2.
- Theorem B of `problem_b.md` (cell reduction) holds for any finite twist set. Its proof uses only the listed twists.

**Consequences for every LD(p, s), all p, s, C:**
1. **Any torus 𝕋^D.** m(E_j) ≤ 1/4 for each class, and m(E_j + K[2]) ≤ 3/10 (Theorem A and Cor. A4). Neither excludes 1/5.
2. **K = 𝕋.**
   - Each class has m(E_j) ≤ μ* = 0.23857 (`freiman_circle.md` Thm 4.2).
   - Each class has m(E_j ∩ (E_j + ½)) ≥ 0.1189, so c(z) = c(z+½) on a set of measure ≥ 0.5949 (Cor. 4.3).
3. **K = 𝕋, conditional.** Under hypothesis (Z) of `freiman_circle.md` Thm 4.4 (CGG Conj. 1.2 for |A| ∈ [(1/5 − ε)p, (μ* + ε)p]), every set admissible for {d, 2d} has m(E) < 1/5. Hence **no LD(p, s) family on 𝕋 is run-free for k = 5**, for any p, s, C and any measurable balanced colouring.
4. **Reduction statement.** A run-free LD(p, s) for k = 5 exists on 𝕋 only if Problem B₂ on 𝕋 has a solution, which needs a counterexample to Conjecture B (two-twist form) at density 1/5. The paper's remark after Prop. 12 ("the family of Proposition 12 cannot be a counterexample on ℝ/ℤ" under the 3k−4 conjecture) thus extends verbatim to **all** LD(p, s) on ℝ/ℤ.

## 4. Numerics

**4.1 Two-twist cell search (NUMERICAL, exact; `alpha.c`, `run_half1d.sh`, `RESULTS_half1d.txt`, `RESULTS_half2d.txt`).**
- *Method.* `alpha.c` is a branch-and-bound for the largest admissible A ⊂ ℤ/N₁ × ℤ/N₂ against an **arbitrary**, possibly asymmetric, twist set with slack {−1, 0, 1}^D (exact criterion, Theorem B of `problem_b.md`).
  - The masks solve the linear equation for the third point in all 19 patterns of (x, y, w) ∈ {u, v, t}³, so no symmetry of T is assumed. (`cells.c` of `problem_b` relies on T = −T, which fails here.)
  - Cell 0 ∈ A by translation invariance.
- *Validation.* 300 random asymmetric T on ℤ/N (N ≤ 15) against brute force (`brute_check.py`), and 60 random T on 3×3 to 4×4 grids (`brute2d.py`): 0 mismatches. For N ≤ 24, `problem_b/check_alpha.py half` gives the same values.
- *Results, D = 1.* For **every 5 ≤ N ≤ 160** and every δ ∈ ℤ/N ∖ {0} with T = {δ, 2δ}, α₂(N) = ⌊N/6⌋ < N/5. This extends the earlier range N ≤ 60.
- *Rounding.* The rounding lemma of `problem_b.md` §3 holds verbatim for {d, 2d}: if Nd = δ + θ with θ < ½, use δ; if θ > ½, use δ + 1; if θ = ½, use resolution 2N. So cell colourings with **real** d are excluded for N ≤ 80.
- *Results, D = 2 (T = {d, 2d}, every d on the grid).*

| grid | cells | α₂ | cells/5 |
|---|---|---|---|
| 5×5 | 25 | 1 | 5 |
| 6×6 | 36 | 6 | 7.2 |
| 8×8 | 64 | 8 | 12.8 |
| 9×9 | 81 | 9 | 16.2 |
| 5×10 | 50 | 5 | 10 |
| 6×12 | 72 | 12 | 14.4 |
| 10×10 | 100 | 10 | 20 |
| 11×11 | 121 | 11 | 24.2 |
| 12×12 | 144 | 24 | 28.8 |
| 6×18 | 108 | 18 | 21.6 |
| 10×15 | 150 | 20 | 30 |

Every case has α₂ ≤ cells/6. The best shift is always d = (0, 2) or (0, 4); the maximising sets were not inspected.

**4.2 Direct search over C (NUMERICAL, heuristic; `ld_search.py`, `RESULTS_ld_search.txt`).** C takes values in (1/N)ℤ. The search uses 15 random restarts with 60 hill-climbing steps, and computes α(T_C) exactly by `alpha.c`.

| (p, s) | N | best α | \|T\| | note |
|---|---|---|---|---|
| (3,1) | 30, 60 | 5, 10 = N/6 | 4 | T = {±d, ±2d} |
| (3,2) | 30 | 5 | 10 | |
| (3,2) | 36 | 4 | 7 | |
| (5,1) | 30, 60 | 2, 5 | 5, 20 | |
| (7,1) | 30, 42 | 2, 2 | 24 | |
| (5,2) | 30 | 0 | 30 | the search found no C with 0 ∉ T |

By Theorem 1, α(T_C) ≤ α₂(N) ≤ ⌊N/6⌋ is automatic. The search shows that for p ≥ 5 the extra twists cost much more. **HEURISTIC:** LD(3,1) and its lifts, where C factors through ℤ/3, are the most permissive LD families.

**4.3 How many values C needs (NUMERICAL, exhaustive; `mincolours.py`).** For generic values, Δ = 0 formally ⇔ ua, ub, uc lie in one fibre of C. So the minimum |C(U)| with 0 ∉ T is the least number of colours of U with no monochromatic scaled triple:

| p (s = 1) | 3 | 5 | 7 | 11 | 13 | 17 | 19 | 23 |
|---|---|---|---|---|---|---|---|---|
| min \|C(U)\| | 2 | 4 | 3 | 4 | 4 | 4 | 4 | 5 |

For s = 2 the values are 2, 4, 3 for p = 3, 5, 7, the same as for s = 1. So p ≥ 5 forces C to take at least 3 values, and T then contains several independent patterns {d_u, 2d_u}. 0 ∉ T is never impossible: the "never" case did not occur.

**4.4 Monte Carlo of the full process (NUMERICAL; `sim.py`, `RESULTS_sim.txt`).** Each run uses a = random integer mod p^14, with θ, α, u, U drawn independently. The exact column is P(run) = Σ_t P(t)·N_c(t), with N_c exact for cell colourings: N_c(t/N) = N^{−2} Σ_j Σ_{a,b∈A_j} (¼[2b−a+t−1 ∈ A_j] + ½[2b−a+t ∈ A_j] + ¼[2b−a+t+1 ∈ A_j]).

| process (colouring) | exact P(run) | MC, 2·10⁵ samples |
|---|---|---|
| LD(3,1), d = 1/3, 5 arcs | **1/180** = 0.005556 | 0.00534 ± 0.00016 |
| LD(3,1), d = 1/3, 6 arcs | 0 | 0 |
| LD(5,1), best C at N = 30, 5 arcs | 251/7200 = 0.03486 | 0.03493 ± 0.00041 |
| LD(7,1), best C at N = 42, 5 arcs | 0.03338 | 0.03293 ± 0.00040 |
| LD(3,2), best C at N = 30, 5 arcs | 0.03886 | 0.03907 ± 0.00041 |

- **Axioms.** The total-variation distance between the law of (a mod p, (X_h − X_0)_{h<4}) and its dilated version, (D_q) for q ≠ p and (D_p) on {p | a}, with 4·10⁴ samples each:
  - LD(5,1): 0.059–0.062 for q = 2, 3, 5, 7, against a same-law baseline of 0.061.
  - LD(3,1) with 6 arcs: 0.045–0.047, against a baseline of 0.049.
  - All are at noise level, as Theorem 4 of `dp_axiom.md` predicts.
- **No run-free k = 5 candidate exists to simulate.** Every colouring that the theory allows is already excluded by §4.1 in the searched range.

## 5. Open points

- **Problem B₂ on 𝕋^D, D ≥ 2.** This is the only remaining room for an LD barrier at k = 5. Only m(E) ≤ 1/4 is proved. 11 small grids give α₂ ≤ cells/6 (§4.1), and Cor. A4 forces strong K[2]-periodicity.
- **Problem B₂ on 𝕋 unconditionally.** This is the gap 1/5 ≤ m ≤ 0.2386 of `freiman_circle.md`.
- **Stronger patterns for p ≥ 5 (HEURISTIC).** For p ≥ 5, T contains {d_u, 2d_u} for every u, ±e_u, and translates C(2u) − 2C(u) + C(U) of the whole image. A proof that these force m(E) ≤ 1/6 directly, without Conjecture B, was not attempted.
- **Non-LD processes.** Other twisted-Bohr models and non-Bohr processes are untouched by this note.

## Scripts (`scripts/ld_families/`)

| file | purpose |
|---|---|
| `twist.py` | law of the triple (closed form and brute force), the twist set, and checks of Theorem 1 and symmetry |
| `alpha.c` | exact α for arbitrary twist sets on ℤ/N₁ × ℤ/N₂ (`-DW=2` builds `alpha2` for N ≤ 128 cells) |
| `brute_check.py`, `brute2d.py` | independent brute-force validation of `alpha.c` |
| `run_half1d.sh` | the D = 1 two-twist run up to N = 160 |
| `ld_search.py` | hill-climbing over C for given (p, s, N) |
| `mincolours.py` | minimum image size of C with 0 ∉ T |
| `sim.py` | Monte Carlo of LD processes, the exact run formula, and TV checks of (D_q), (D_p) |

Total compute was about 20 minutes wall-clock.

> **Tools.** The exact searches are now run with the multithreaded Rust ports in `search/` (`make search` → `target/release/<name>`, same arguments and output as the C program of the same name). The C files are kept as reference implementations; `make rust-search` checks the two agree bit-for-bit (`scripts/rust_port/VALIDATION.txt`).
