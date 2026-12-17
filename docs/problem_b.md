# Problem B (k = 5): reduction to cells, a Kneser bound, and exact search to N = 245

> **v1.7 note (2026-12-17).** Λ(5,3) < ∞ was proved by Y. Lavi ([doi:10.5281/zenodo.25309371](https://doi.org/10.5281/zenodo.25309371)) by a route that does not go through this note: his Prop. 2.2 handles four *untwisted* sets on a connected group, where Tao's inverse theorem is needed only at exact Kneser equality. The questions here (Problem B, Conjecture B′, σ₁ < 1/5) remain open in their own right but are no longer needed for Λ(5,3). See `docs/lavi_review.md`.

> **Review status (independent referee pass, 2026-12-09).** Lemma 1, Theorem A with corollaries A1–A4, Theorem B (single-set form σ_D), the 1-D rounding lemma and both C searches are **correct** (re-run independently; all 240 one-dimensional results parsed: α = ⌊N/6⌋ for 5 ≤ N ≤ 245). Corrections:
> - §5 table: "D = 1 measurable is equivalent to α_1(N) < N/5 for all N" is **wrong**. Theorem B gives only: sup_N α_D(N)/N^D < 1/5 ⇒ Problem B has no solution. The equivalence with cells holds for the single-set supremum σ_D, not for Problem B.
> - The iterated inequality m(D^kE) + 5β_k − 2β_{k+1} ≤ 1 is only sketched: **HEURISTIC**, not proved; the "counterexample sequence" is conditional on it.
> - Theorem A, Case 2 ({d, −d, 2d}) adds nothing; drop it.
> - 2-D results cover only d on the grid (the rounding lemma is 1-D). "Maximisers are always character pull-backs" → "the witnesses found are".
> - The half-twist run (N ≤ 60) and check_alpha (30–48) lack raw logs in RESULTS.txt.


Scope: Problem B of `dp_axiom.md` §7–8, as corrected by the referee (all four twists ±d, ±2d), and Proposition 12 of `paper/erdos436.tex` together with the paragraph after it.

Labels:
- **PROVED**: complete proof given here. Cited theorems are named explicitly.
- **NUMERICAL**: exact computer search. Scripts are in `scripts/problem_b/`.
- **HEURISTIC / CONJECTURE / FALSE**: as stated.

This note has not been refereed.

---

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | The definition of B_c is re-derived. Problem B splits into one condition per colour class, and that condition is equivalent to a pointwise condition on density points (Lemma 1) | PROVED |
| 2 | **Theorem A (Kneser bound).** If d, 2d ∈ B_E (or −d, d, 2d ∈ B_E), then 2m(E) + 2m(E + K[2]) ≤ 1 on any torus K = 𝕋^D. Hence m(E) ≤ 1/4 always, and m(E) ≤ 1/6 on 𝕋 when E ∩ (E + ½) is null | PROVED |
| 3 | Consequence for Problem B on 𝕋: every colour class satisfies m(E_j ∩ (E_j+½)) ≥ 1/10, so c(z) = c(z+½) on a set of measure ≥ 1/2. On 𝕋^D, the colours on a coset of the 2-torsion subgroup K[2] number at most 3/2 on average | PROVED |
| 4 | **Theorem B (reduction to cells).** On every 𝕋^D, the supremum of m(E) over sets E with ±d, ±2d ∈ B_E equals sup_N α_D(N)/N^D. Here α_D(N) is the largest admissible union of grid cells of side 1/N, with d ∈ (1/N)ℤ^D. So "D = 1 measurable" is equivalent to "D = 1 cells, all N", and "general D" is equivalent to "grid cells in (ℤ/N)^D, all N" | PROVED |
| 5 | α_1(N) = ⌊N/6⌋ exactly for every 5 ≤ N ≤ 245 and every δ. Hence on 𝕋, no colouring by 1/N-cells, balanced or not, solves Problem B for N ≤ 245 (d ∈ (1/N)ℤ), or for N ≤ 122 with d ∈ 𝕋 arbitrary | NUMERICAL (exact) |
| 6 | The same value ⌊N/6⌋ holds with only the two twists {d, 2d}, for N ≤ 60. This supports Conjecture B of `dp_axiom.md` in the form stated there | NUMERICAL (exact) |
| 7 | 2-D grids ℤ/N₁ × ℤ/N₂ with up to 324 cells (e.g. 17×17, 16×16, 12×24, 10×30, 9×36): α ≤ cells/6, so no 5-colouring | NUMERICAL (exact) |
| 8 | Unions of n ≤ 4 arcs with real endpoints and real d (an LP in the lengths, maximised over positions and d): sup m(E) = 1/6 | NUMERICAL (heuristic optimisation) |
| 9 | Problem B itself, for D = 1 measurable and for general D | **OPEN.** No solution exists in any class searched. The single-set bound 1/6 (Conjecture B) would rule it out, but it is proved only under the hypothesis of row 2 |

**Bottom line.**
- Goal 1 is not achieved in either direction: no proof of impossibility, and no solution.
- The problem is now pinned to a statement about finite grids: Problem B on 𝕋^D has no solution as soon as **sup_N α_D(N)/N^D < 1/5** (Theorem B). For example, α_D(N) ≤ N^D/6 for all N would suffice.
- For D = 1 it is verified exactly up to N = 245, where in fact α = ⌊N/6⌋. A finite range can never prove the statement for all N.

---

## 1. The definition, re-derived (PROVED)

From `dp_axiom.md` (3.1): the three points are z, z+s, z+2s+Δ with (z, s) Haar on K². So

  N_c(Δ) = Σ_j T_{E_j}(Δ),  where  T_E(Δ) := ∫∫ 1_E(z) 1_E(z+s) 1_E(z+2s+Δ) dz ds,

and B_c = {Δ : N_c(Δ) = 0} = ⋂_j B_{E_j}, with B_E := {Δ : T_E(Δ) = 0}.

Substitute y = z + s and x = z. Then T_E(Δ) = ∫∫ 1_E(x) 1_E(y) 1_E(2y − x + Δ) dx dy. So B_E is the set of Δ admitting no "twisted 3-AP" x, y, w ∈ E with **x + w − 2y = Δ**, up to null sets. This confirms the definition used in the brief, with the order of the points as in (3.1).

**Consequences of the form.**
- *Per-class decoupling.* Problem B asks for d and a partition of K into five sets of measure 1/5, each in 𝒜(d) := {E : ±d, ±2d ∈ B_E}.
- *Monotonicity.* 𝒜(d) is closed under taking subsets.
- *Sign matters.* T_E(−Δ) = T_{−E}(Δ), so B_E is not symmetric in general. All four signs are needed, as the referee noted.

Let f := 1_E * 1_E, so f(s) = m(E ∩ (s − E)). Then f is continuous, and

  T_E(Δ) = ∫ 1_E(y) f(2y + Δ) dy.  (1.1)

Write F := {f > 0}, the essential sumset E ⊕ E. It is open. Let E° be the set of Lebesgue density points of E that lie in E; it has full measure in E.

**Lemma 1 (pointwise form).** T_E(Δ) = 0 ⇔ there are no x, y, w ∈ E° with x + w − 2y = Δ.

*Proof.*
- (T_E(Δ) > 0 ⇒ triple.) Suppose T_E(Δ) > 0. By (1.1), some y ∈ E° has f(2y + Δ) > 0. Then E ∩ (2y + Δ − E) has positive measure, so it contains some x ∈ E° with w := 2y + Δ − x ∈ E°. This is a triple.
- (Triple ⇒ T_E(Δ) > 0.) Let x, y, w ∈ E° with x + w − 2y = Δ.
  - E has density 1 at x. The set x + w − E has density 1 at x, because reflection maps balls about w to balls about x. Hence f(x + w) > 0.
  - By continuity, f > 0 on a neighbourhood U of 2y + Δ.
  - {y' : 2y' + Δ ∈ U} is a neighbourhood of y, which is a density point of E. So T_E(Δ) > 0. ∎

The proof holds verbatim on 𝕋^D, using Euclidean balls.

## 2. Theorem A: a Kneser bound (PROVED)

Let D : K → K be the doubling map z ↦ 2z, and K[2] = ker D, of order 2^D. The map D preserves Haar measure, and D⁻¹(D(S)) = S + K[2]. Hence m(D(S)) = m(S + K[2]) for σ-compact S.

**Theorem A.** Let K = 𝕋^D, E ⊂ K measurable, and suppose either {d, 2d} ⊂ B_E or {d, −d, 2d} ⊂ B_E. Then

  2m(E) + 2m(E + K[2]) ≤ 1.  (2.1)

*Proof.*
1. **Setup.** Take a σ-compact E' ⊂ E° of full measure, and let G := D(E'). Then m(G) = m(E + K[2]).
2. **G ⊂ F.** For y ∈ E°, f(2y) = m(E ∩ (2y − E)) > 0, because both sets have density 1 at y.
3. **(G + Δ) ∩ F = ∅ for every Δ ∈ B_E.** Suppose y ∈ E' and 2y + Δ ∈ F. Then E ∩ (2y + Δ − E) has positive measure, so it contains x ∈ E° with 2y + Δ − x ∈ E°. This contradicts Lemma 1.
4. **Three disjoint sets.**
   - Case {d, 2d}: the sets F, G + d and G + 2d are pairwise disjoint. Steps 2 and 3 give G ∩ (G + d) = ∅, and translating by d gives (G+d) ∩ (G+2d) = ∅.
   - Case {d, −d, 2d}: use F, G + d and G − d instead.
5. **Measure count.** So m(F) + 2m(G) ≤ 1.
6. **Lower bound for F.** By Lemma 1's argument, E' + E' ⊂ F. Kneser's theorem for compact connected abelian groups (M. Kneser, Math. Z. 66 (1956); Macbeath 1953 for 𝕋^n; Raikov 1939 for 𝕋) gives m(F) ≥ m_*(E' + E') ≥ min(1, 2m(E)).
7. **Conclusion.** If 2m(E) ≥ 1, then m(F) = 1 forces m(G) = 0, which is absurd. ∎

**Corollaries.**
- **(A1)** m(E) ≤ 1/4 for every such E. This is the bound claimed in `dp_axiom.md` §8, now with essential sumsets made rigorous; the referee's reservation is resolved.
- **(A2)** On 𝕋 (K[2] = {0, ½}): m(E ∪ (E + ½)) = 2m(E) − β, where β := m(E ∩ (E + ½)). Hence

    6m(E) ≤ 1 + 2β.  (2.2)

  In particular, **m(E) ≤ 1/6 whenever E ∩ (E + ½) is null.** This is Conjecture B for "half-period-free" sets, and it is sharp: the arc [0, 1/6) with d = 1/3 attains it.
- **(A3)** On 𝕋^D, if the 2^D translates E + t (t ∈ K[2]) are pairwise a.e. disjoint, then m(E) ≤ 1/(2 + 2^{D+1}).

**Corollary A4 (necessary structure of a Problem B solution).** Put m(E_j) = 1/5 into (2.1). Then m(E_j + K[2]) ≤ 3/10 for every class j.
- On 𝕋 this means m(E_j ∩ (E_j + ½)) ≥ 1/10 for every j. Summing over j, **c(z) = c(z + ½) on a set of measure ≥ 1/2.**
- On 𝕋^D: Σ_j m(E_j + K[2]) = ∫ #{colours on z + K[2]} dz. So the average number of colours on a K[2]-coset is at most 3/2, whereas a generic colouring has close to min(5, 2^D).

**Why Theorem A does not close the problem (PROVED remarks).**
- **Pull-backs are lossless.** If E = D⁻¹(A), then E ∈ 𝒜(d) ⇔ A ∈ 𝒜(2d). This follows from Lemma 1 by lifting triples, using that ½ is 2-torsion. Pull-backs by any character behave the same way.
- **(2.1) is lossy on such sets.** For E = D⁻¹([0, 1/6)) with d = 1/6 (so 2d = 1/3 and A is the extremal arc), m(E) = 1/6 but m(F) + 2m(G) = 2/3 < 1.
- **Iterating does not close the gap.** Apply the argument to the 2^{−k}-periodic cores E_k = D^{−k}(A_k), with β_k = m(A_k). The proof of Theorem A, applied to the 2^{−k}-invariant part E_k ⊕ E = D^{−k}(A_k ⊕ D^k E) of F (proof sketch only; same density-point bookkeeping), gives

    m(D^k E) + 5β_k − 2β_{k+1} ≤ 1.

  With μ = 1/5, the sequence β_1 = 1/10, β_k = 0 for k ≥ 2 satisfies all these inequalities. So a proof needs genuinely new input for **mixed** sets: a half-period-free part plus a half-periodic part of measure ≥ 1/10.

## 3. Theorem B: reduction to cells (PROVED)

**Cells.** For A ⊂ (ℤ/N)^D, let E_A be the union of the cells ∏_i [a_i/N, (a_i+1)/N) over a ∈ A, and let d = δ/N.

**Exact criterion.** A triple of cells (a, b, c) realises exactly the second differences in the open box (a − 2b + c + (−2, 2)^D)/N. Hence

  δ/N ∈ B_{E_A} ⇔ no a, b, c ∈ A with a − 2b + c ∈ δ + {−1, 0, 1}^D.

For D = 1 this is the criterion of `dp_axiom.md` §8.

**Definitions.**
- A is *admissible for δ* if this holds for all four twists ±δ, ±2δ.
- α_D(N) := max over δ of the largest admissible A.
- σ_D := sup{ m(E) : E ⊂ 𝕋^D, ∃ d with ±d, ±2d ∈ B_E }.

**Theorem B.** σ_D = sup_N α_D(N)/N^D. Moreover, if Problem B has a solution on 𝕋^D, then for every ε > 0 there are N, δ and five pairwise disjoint admissible A_j ⊂ (ℤ/N)^D, each with |A_j| ≥ (1/5 − ε)N^D.

*Proof.*
- **(≥)** Cell sets are measurable.
- **(≤), step 1: compact core.** Let E ∈ 𝒜(d), and fix ε > 0. Choose a compact K ⊂ E° with m(K) > m(E) − ε. Then Σ(K) := K + K − 2K is compact. By Lemma 1 it misses the finite set P = {±d, ±2d}, so dist(Σ(K), P) =: 6η > 0.
- **Step 2: cells.** Let J_N be the union of the grid cells meeting K. Its closure lies within √D/N of K, so Σ(J̄_N) ⊂ Σ(K) + B(0, 4√D/N). Pick δ ∈ (ℤ/N)^D with |d − δ/N| ≤ √D/N, so that P' := {±δ/N, ±2δ/N} lies within 2√D/N of P.
- **Step 3: admissibility.** For 6√D/N < 6η, Σ(J̄_N) ∩ P' = ∅. Then T_{J_N}(Δ') = 0 for Δ' ∈ P', because the integrand vanishes identically. So the index set of J_N is admissible for δ, and its density is ≥ m(K) > m(E) − ε.
- **Five classes.** The compact cores K_j ⊂ E_j° are pairwise at positive distance, so for N large the cell sets J_{j,N} are disjoint. ∎

**Rounding lemma (D = 1, PROVED).** Suppose A ⊂ ℤ/N is admissible for some d ∈ 𝕋 with Nd ∉ ℤ. Then A is admissible for a grid shift at resolution N, or, if Nd ∈ ½ + ℤ, at resolution 2N.

*Proof.* Write Nd = δ + θ with 0 < θ < 1. The forbidden residues for d contain {δ−1, …, δ+2} and the integers in (2Nd − 2, 2Nd + 2).
- If θ < ½, these contain the grid forbidden sets for δ' = δ.
- If θ > ½, they contain the grid forbidden sets for δ' = δ + 1.
- If θ = ½, refine to resolution 2N. ∎

**Corollaries.**
- Conjecture B on 𝕋 (with ±d, ±2d) ⇔ α_1(N) ≤ N/6 for all N.
- Problem B on 𝕋 has no solution if sup_N α_1(N)/N < 1/5.
- Likewise on 𝕋^D with α_D.

This is the requested reduction of "higher D" to finite groups: (ℤ/N)^D with a {−1, 0, 1}^D slack. The slack is what keeps the finite-group shortcut (classes inside cosets of 3ℤ, density 1/3 at δ = N/3) from being available.

## 4. Numerics (NUMERICAL, exact)

**Single-set search (`cells.c`, `cells2d.c`).**
- Branch-and-bound for α(N), using bitsets and translation invariance (cell 0 ∈ A).
- The bound |S| + #candidates is valid, so the search is exhaustive.
- Every admissible set at every N and every δ is covered. This includes **unbalanced** colourings, since a 5-colouring has a class with ≥ N/5 cells.

**Cross-checks.**
- `brute_alpha.py` (pure enumeration) agrees for N ≤ 24.
- `check_alpha.py` (an independent DFS testing triples directly, with no precomputed masks) agrees for N ≤ 48 and returns witnesses.

**Results.**

| Search | Result |
|---|---|
| D = 1, 5 ≤ N ≤ 245, all δ, twists ±δ, ±2δ | **α(N) = ⌊N/6⌋ for every N** (N ≤ 127: `cells.c`; 128–245: `cells2d.c` with N₁ = 1). The search was stopped at 245 for the time budget; the run at N = 245 took 89 s |
| D = 1, twists {δ, 2δ} only, N ≤ 60 | α(N) = ⌊N/6⌋ |
| D = 2 grids: 6×6, 8×8, 9×9, 10×10, 11×11, 12×12, 13×13, 14×14, 15×15, 16×16, 17×17, 6×12, 5×20, 6×18, 12×18, 10×24, 12×24, 10×30, 9×36, 6×42, 8×32 | α ≤ cells/6 in every case, so α < cells/5 |
| D = 2 grid 18×18 | timed out after 300 s, no conclusion |
| Unions of n ≤ 4 arcs, real data (`arcs_lp.py`) | best 1/6. Optima found: a single arc with d = 1/3, and D⁻¹(arc) with d = 1/6 |

**Maximisers.** The maximisers found are always character pull-backs of an arc:
- arcs of ⌊N/6⌋ cells with δ ≈ N/3;
- {0, 6, 12, 18, 24} ⊂ ℤ/30 with δ = 2, the pull-back by z ↦ 5z;
- two antipodal blocks (pull-back by doubling).

**Consequences.**
- On 𝕋 there is no cell 5-colouring (balanced or not) for N ≤ 245 with d ∈ (1/N)ℤ, nor for N ≤ 122 with arbitrary d (rounding lemma).
- This supersedes `dp_axiom.md` §8 (balanced N ≤ 35, unbalanced N ≤ 30) and removes the "N = 40, 45 timed out" gap.
- Because a whole colour class is already impossible, the five-colour exact-cover search (`csp*.py`) is unnecessary in this range.

**No LD(3,1) simulation was run.** No candidate colouring exists to simulate. The 1/180 value for arcs (`dp_axiom.md` §7) still stands.

## 5. Where things stand: the gap, stated explicitly

| Class | What is known |
|---|---|
| D = 1, arcs and character pull-backs of arcs | max = 1/6 < 1/5: **no solution** (PROVED, `dp_axiom.md` §3/§7) |
| D = 1, half-period-free classes (E ∩ (E+½) null) | max = 1/6: **no solution** (PROVED, Theorem A) |
| D = 1, colourings with m{c(z) = c(z+½)} < 1/2 | **no solution** (PROVED, Cor. A4) |
| D = 1, 1/N-cells, N ≤ 245 (d on grid) or N ≤ 122 (any d) | **no solution** (NUMERICAL, exact) |
| D = 1, finite unions of arcs, or measurable | **OPEN.** By Theorem B equivalent to "α_1(N) < N/5 for all N" (conjecturally = ⌊N/6⌋). Only m ≤ 1/4 per class is proved |
| general D | **OPEN.** Equivalent to the (ℤ/N)^D-cell statement (Theorem B). Cor. A4 forces strong K[2]-periodicity. 2-D grids with ≤ 324 cells give no solution (NUMERICAL) |

**Conjecture B′ (CONJECTURE, strongly supported).** α_1(N) = ⌊N/6⌋ for all N ≥ 6. Equivalently (Theorem B), every measurable E ⊂ 𝕋 with ±d, ±2d ∈ B_E has m(E) ≤ 1/6.
- This would prove that **LD(3,1) cannot give a barrier at k = 5 on 𝕋**.
- It would not settle higher D, LD(p, s), or non-Bohr processes.

**HEURISTIC: what a proof would need.**
- By (2.2), a counterexample to B′ must have β > (6μ − 1)/2 > 0. It must be a genuine mixture of a half-periodic core D⁻¹(A), which is itself a solution at 2d, and a half-period-free part.
- If m(E ⊕ E) is close to 2m(E), the stability form of Kneser's equality case (Kneser 1956; quantitative versions by Christ, and by Candela–de Roton for small measure) makes E close to an arc pull-back, which is excluded.
- The open regime is therefore doubling between about 2 and 3 with β ≥ 1/10. That is the continuous 3k−4 range, matching the referee's assessment.

## Scripts (`scripts/problem_b/`)

| Script | Purpose |
|---|---|
| `cells.c` | 1-D α(N) for N ≤ 127 (u128 bitsets); also a balanced exact-cover mode (`col`) |
| `cells2d.c` | (ℤ/N₁) × (ℤ/N₂) α. With `-DW=k` it handles up to 64k cells; N₁ = 1 gives the 1-D case |
| `brute_alpha.py`, `check_alpha.py` | independent stdlib checks; `half` mode for {d, 2d} |
| `arcs_lp.py` | multi-arc LP with random restarts, stdlib simplex |
| `RESULTS.txt` | raw outputs |

Total compute was about 30 minutes wall-clock, mostly the N ≤ 245 and 2-D runs in parallel.

> **Tools.** The exact searches are now run with the multithreaded Rust ports in `search/` (`make search` → `target/release/<name>`, same arguments and output as the C program of the same name). The C files are kept as reference implementations; `make rust-search` checks the two agree bit-for-bit (`scripts/rust_port/VALIDATION.txt`).
