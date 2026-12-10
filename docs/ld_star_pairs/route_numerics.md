# LD*(3,1), one colour pair: LP/SDP/Fourier bounds, exact optima, and why "< 1/5 for one pair" is the wrong target

Open item `non_ld.md` §5 (Prop. 5.3/5.4, table §5.5). Author: LP/Fourier route agent, 2026-12-10.
Labels: **PROVED** (complete argument here, citing other notes or literature by name), **NUMERICAL** (exact
solver output with independently re-checked witnesses, or floating-point SDP/LP where stated), **HEURISTIC**.
Scripts: `scripts/ld_star_pairs/numerics_{exact,extremal,lp,sdp}.py` (venv with ortools, scipy/HiGHS, cvxpy/Clarabel).

**Refereed 2026-12-10** (`REVIEW.md` §3). Must-fixes 1–3 and 9 are applied below: Lemma 2 (hypothesis a, b > 0, step 1), the max |A|+|B| pattern (N = 15, 21) and the count of N values, and Theorem 3 (superseded by the effective bound of `route_3k4.md` Cor. 1). Notation: W1–W4 as in `route_structure.md` §1; σ₁ is the Problem B supremum.

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | The pair problem: (A, B) on 𝕋 with no x + w = 2y whose word (x, y, w) ∈ {A,B}³ is non-constant. Equivalently (A+B) ∩ 2·A, (A+B) ∩ 2·B, (A+A) ∩ 2·B and (B+B) ∩ 2·A are all null | PROVED (re-derived from Prop. 5.3) |
| 2 | **The pair problem contains Problem B.** (E, E + d) is admissible iff E is admissible at ±d, ±2d. So any bound min(α, β) < 1/5 for a single pair proves σ₁ < 1/5, which is the open D = 1 gap of `problem_b.md` and `freiman_circle.md` Thm 4.4. Any bound < 0.2386 would improve Thm 4.2 | PROVED (one line), **barrier** |
| 3 | **Strict 1/4 for pairs.** There is c < 1/4 with min(m(A), m(B)) ≤ c for every admissible pair on 𝕋. Uses Kneser stability (Tao 2018, Thm 1.5, verified by the referee) plus the arc lemma. The constant is ineffective. **Superseded** by the effective, ratio-uniform bound sup min(α, β) ≤ 0.24449 of `route_3k4.md` Cor. 1 | PROVED, superseded |
| 4 | Arc pairs with both lengths a, b > 0: 3(a + b) ≤ 1, so min ≤ 1/6 | PROVED (corrected after review) |
| 5 | Level-2 Fourier/LP (autocorrelations + pattern inequalities + matrix positivity): pseudo-solution "random pair" up to density 1/2 | PROVED (explicit pseudo-solution) |
| 6 | Level-3 local LP + positivity: restricted to a grid of 𝕋, value 1/2 (pseudo-solution = 1/N-periodic pair). In plain ℤ/N with 3 ∤ N, value 1/3 (pseudo-solution: the ℤ/3-coset pair with the phase of the step randomised) | NUMERICAL (HiGHS) + explicit explanation |
| 7 | Lasserre-type SDP (level-3 moments, localizing PSD for A, B, O) in ℤ/p: feasible up to ≈ ⌊p/4⌋ (p = 29, 37, 41: 7, 9, 10). It reproduces the Kneser ceiling, not the truth (~p/6) | NUMERICAL (Clarabel, floating point) |
| 8 | Exact optima in the slack-cell model: max min(\|A\|,\|B\|) = ⌊N/6⌋; max \|A\|+\|B\| with both non-empty is ⌊N/3⌋ for the 18 values of N listed in §4 (13 ≤ N ≤ 42) and for N = 14, 18 (referee), but **not** for N = 15 (value 4) and N = 21 (value 6), found by the referee. So the value is ≤ ⌊N/3⌋ in all tested cases, with deficits at N = 15, 21 (both ≡ 3 mod 6). For 6 \| N, every optimal pair of the min problem is a translate B = A + N/3, either an interval pair or a pull-back of one | NUMERICAL (CP-SAT OPTIMAL, witnesses re-checked; N = 15, 21 by referee SAT) |
| 9 | Pure ℤ/N (no slack) is polluted by torsion. 3 \| N gives 1/3, 4 \| N gives 1/4, 5 \| N gives 1/5. Primes give ⌊p/6⌋ or (p+1)/6 | NUMERICAL |

**Bottom line.**
- No certificate below 1/4 comes from LP, SDP or Fourier relaxations in the tested range. Point 2 explains why none should be expected below 1/5: a single-pair bound < 1/5 is at least as strong as the open single-set statement σ₁ < 1/5.
- What *is* proved is the strict inequality sup min(α, β) < 1/4. Point 3 gives it ineffectively; `route_3k4.md` Cor. 1 gives the effective constant 0.24449, uniform in the ratio β/α.
- To exclude LD*(3,1) one has to use the five-colour partition of 𝕋 × {1, 2} (Prop. 5.3), not one colour at a time.
- Numerically the natural conjecture is the **pair-sum bound α + β ≤ 1/3 whenever both are non-null** (point 8; the deficits at N = 15, 21 are below 1/3, so they are consistent with it). It would imply Conjecture B′ (take B = E + d), and it is tight along both the balanced point (1/6, 1/6) and the degenerate end (1/3, 0⁺).

## 1. The problem (PROVED, re-derivation of Prop. 5.3/5.4)

A colour j of a run-free LD*(3,1) process gives A = c₁⁻¹(j), B = c₂⁻¹(j) ⊂ 𝕋. Run-freeness for j means that no x, y, w with x + w = 2y (points θ, θ+s, θ+2s) have a word (e₁, e₂, e₃) ∈ {1,2}³ that is non-constant (Prop. 5.3).

Up to reversal there are four words: AAB, ABB, ABA and BAB (endpoint, midpoint, endpoint), i.e. the classes W1, W2, W3, W4 of `route_structure.md` §1 (house notation). With density points (Lemma 1 of `problem_b.md`):

  W1: (A+B) ∩ 2·A = ∅,  W2: (A+B) ∩ 2·B = ∅,  W3: (A+A) ∩ 2·B = ∅,  W4: (B+B) ∩ 2·A = ∅ (essentially).

The constant words AAA and BBB are allowed. Taking x = w in BAB gives A ∩ (B + 𝕋[2]) = ∅, so 2·A ∩ 2·B = ∅.

Objectives:
- *balanced* LD*(3,1) needs α = β = 1/5 for every colour;
- the natural single-pair quantities are σ_pair := sup min(α, β) and the Pareto frontier {(α, β)}.

max(α + β) alone is trivial: B = ∅ and A = 𝕋 is admissible (`sum` in §5).

**Proposition 1 (Problem B inside the pair problem; PROVED).** Let B = E + d. Write x = a₁ + d[e₁ = 2], y = a₂ + d[e₂ = 2], w = a₃ + d[e₃ = 2]. Then x + w − 2y = a₁ + a₃ − 2a₂ + d·([e₁=2] + [e₃=2] − 2[e₂=2]), and the bracket takes the values

  112, 211 → +1;  122, 221 → −1;  121 → −2;  212 → +2.

So (E, E+d) is an admissible pair iff no a₁ + a₃ − 2a₂ ∈ {±d, ±2d}, which is exactly Problem B admissibility. Hence σ_pair ≥ σ₁ ≥ 1/6. ∎

**Consequence (barrier).** A proof of σ_pair < 1/5 proves σ₁ < 1/5. That is the open gap of `problem_b.md` §5; `freiman_circle.md` Thm 4.4 proves it only under the ℤ/p 3k−4 conjecture at density 1/5. A proof of σ_pair < 0.2386 would beat Thm 4.2, which needed CGG. So the honest targets for one pair are (i) strict < 1/4 (done: ineffectively below, effectively 0.24449 in `route_3k4.md` Cor. 1) and (ii) an effective pair version of Thm 4.2 (3k−4 for A+B, Grynkiewicz-type; the 3k−4 agent's route). Excluding LD*(3,1) itself (all colours at 1/5) must use that the five pairs (A_j, B_j) partition 𝕋 × {1,2}.

## 2. Strict inequality below 1/4 (PROVED, ineffective)

**Lemma 2 (arcs; PROVED, corrected after review).** If I, J ⊂ 𝕋 are arcs of lengths **a, b > 0** and (I, J) is admissible, then 3(a + b) ≤ 1. In particular min(a, b) ≤ 1/6.

(The hypothesis b > 0 is needed: I = 𝕋, J = ∅ is admissible, §1.)

*Proof.*
1. If a > 1/2, then 2·I° = 𝕋. Since a, b > 0, the open arc I° + J° is non-empty, so it meets 2·I°, which violates W1 ((A+B) ∩ 2·A = ∅). If b > 1/2, the same argument with 2·J° = 𝕋 violates W2. Contradiction.
2. Otherwise 2·I° = I° + I° is an open arc of length 2a, and likewise 2·J° = J° + J° has length 2b.
3. By §1 the open arcs I°+I°, I°+J° and J°+J° are pairwise disjoint. (The pointwise form of each disjointness is a forbidden word on interior points.)
4. Their lengths are 2a, a + b and 2b. ∎

The bound is attained by I = [0, 1/6), J = I + 1/3 (the LD(3,1) arcs).

> **Superseded (referee, `REVIEW.md` §3 item 4).** `route_3k4.md` Cor. 1 gives the *effective* bound sup min(α, β) ≤ 0.24449 for every admissible pair, uniformly in β/α. Theorem 3 is kept only as the qualitative argument; for constants see `route_3k4.md`. It is not to be stated as a separate result.

**Theorem 3 (PROVED, using Tao 2018; superseded).** There is c < 1/4 such that every admissible pair on 𝕋 has min(m(A), m(B)) ≤ c.

*Cited.* T. Tao, *An inverse theorem for an inequality of Kneser*, Proc. Steklov Inst. Math. 303 (2018); arXiv:1711.04337, Theorem 1.5. Statement (checked by the referee against the arXiv text, `REVIEW.md` §3 item 4):
- G is compact connected abelian; A, B ⊂ G are measurable;
- m(A), m(B) and 1 − m(A) − m(B) are all ≥ ε;
- m(A +_δ B) ≤ m(A) + m(B) + δ for δ ≤ δ₀(ε), where A +_δ B = {1_A * 1_B ≥ δ};
- conclusion: there are a continuous surjective homomorphism φ : G → 𝕋 and compact arcs I, J with m(A Δ φ⁻¹I) ≤ ε and m(B Δ φ⁻¹J) ≤ ε;
- A ≠ B is allowed; δ₀(ε) is not explicit.

*Proof.*
1. **Near-equality in Kneser.** Prop. 5.4 gives m(A ⊕ B) + m(2·A) + m(2·B) ≤ 1, where A ⊕ B := {1_A * 1_B > 0} ⊇ A +_δ B, and m(2·A) = m(A + 𝕋[2]) ≥ α. So m(A +_δ B) ≤ 1 − α − β = (α + β) + (1 − 2(α + β)).
2. **Setup of the contradiction.** Suppose pairs (A_n, B_n) exist with min(α_n, β_n) ≥ 1/4 − η_n and η_n → 0. Then α_n + β_n ≤ 1/2 (Kneser), so the excess in step 1 is ≤ 4η_n.
3. **Apply Tao.** Choose ε_n → 0 with 4η_n ≤ δ₀(ε_n) (pass to a subsequence). The measure hypotheses hold: the densities are ≈ 1/4 and 1 − α − β ≥ 1/2. Tao gives k_n ≠ 0 and arcs I_n, J_n with m(A_n Δ φ_{k_n}⁻¹ I_n) ≤ ε_n, and the same for B_n.
4. **Pattern counts are L¹-continuous.** Each pattern count Λ_w(C₁, C₂, C₃) = ∫∫ 1_{C₁}(x) 1_{C₂}(x+s) 1_{C₃}(x+2s) dx ds satisfies |ΔΛ| ≤ Σ m(C_i Δ C′_i), because (x, s) ↦ x + js is measure-preserving.
5. **Pull-backs preserve counts.** (x, s) ↦ (kx, ks) preserves Haar measure on 𝕋², so Λ_w(φ_k⁻¹I, φ_k⁻¹J) = Λ_w(I, J).
6. **Transfer to arcs.** Hence Λ_w(I_n, J_n) ≤ 3ε_n for all six non-constant words w, and |I_n|, |J_n| ≥ 1/4 − η_n − ε_n.
7. **Limit arcs.** Pass to a subsequence whose arc endpoints converge, to arcs I*, J* with |I*|, |J*| ≥ 1/4. Λ_w is continuous under L¹ convergence of arcs, so Λ_w(I*, J*) = 0. By Lemma 1 of `problem_b.md` (density points), (I*, J*) is admissible.
8. **Contradiction.** Lemma 2 gives 3(|I*| + |J*|) ≤ 1, but |I*| + |J*| ≥ 1/2. ∎

**Remarks.**
- The same proof gives sup (α + β)/2 < 1/4 over pairs with min(α, β) ≥ ε₀, for each ε₀ > 0.
- It says nothing at 1/5. At α = β = 1/5 the Kneser chain has slack 1/5, far from the near-equality regime of every available inverse theorem (tmap barrier of `stability-inverse-theorems`).
- Effective constants come from the ℤ/p 3k−4 route (Grynkiewicz Thm 3.3 + Lemma P), not from stability on 𝕋: see `route_3k4.md` Thm 1 and Cor. 1 (0.24449). Theorem 3 is the qualitative pair analogue of `freiman_circle.md` Thm 4.2.

## 3. LP / Fourier relaxations and their pseudo-solutions

Notation:
- r_XY(s) := m{u : u ∈ X, u + s ∈ Y}.
- P_{s,t}(xyz) := m{u : u ∈ x, u+s ∈ y, u+t ∈ z}, for x, y, z ∈ {A, B, O} with O := 𝕋 ∖ (A ∪ B).

All of these are continuous in s and t. The forbidden words vanish identically, not just almost everywhere, because their integral over s is 0 and they are continuous.

Symmetrisation under A ↔ B and x ↦ −x is valid, because the relaxations are convex. Write f := r_AA = r_BB and g := r_AB = r_BA (both even), with α = β. Matrix positivity of R = [[f, g], [g, f]] then reads f̂ ± ĝ ≥ 0.

**3.1 Level 2 (pair correlations; PROVED that it is useless).**
- Valid inequalities: for a forbidden triple (X at y−s, Y at y, Z at y+s), r_XY(s) + r_YZ(s) ≤ m(Y), r_XY(s) + r_XZ(2s) ≤ m(X), and so on. Add f̂ ± ĝ ≥ 0.
- In ℤ/N with N odd, the "random" pseudo-solution f(s) = g(s) = α² (s ≠ 0), f(0) = α, g(0) = 0 satisfies every constraint for α ≤ 1/2.
- So 3-term pattern-freeness is invisible at level 2. This matches the tmap barrier for `fourier-l2-counting`: four zeros give only μ ≤ 1/2.

**3.2 Level 3 local LP (`numerics_lp.py`).** Variables: all P_{s,t} (27 words each), with their 2-point marginals tied to r and the forbidden words zeroed.
- *Grid of 𝕋* ('torus' mode, R̂(0) ⪰ vvᵀ). The value is **1/2** for N = 6…24. The pseudo-solution f ≡ α, g ≡ 0 is the statistics of a pair invariant under 1/N-translations (a pull-back). Seen from the grid, all three points of every triple coincide modulo the period. *Restricting to a grid cannot see inside a cell.* So a grid relaxation never gives a bound on 𝕋 for fixed N.
- *Plain ℤ/N* (R̂(0) = vvᵀ, transferred to 𝕋 by sup_𝕋 ≤ liminf_N value(N)/N, `problem_b.md` Thm B and `freiman_circle.md` Lemma 4.1). The value is **1/3** for N = 7, 11, 13. That is worse than Kneser's 1/4. The LP solution at N = 13 is spectrally flat: f ≡ 0.0925 and g ≡ 0.1204 off 0, f̂ ± ĝ constant off 0. Locally it is the ℤ/3-coset pair (A = 1 + 3ℤ, B = 2 + 3ℤ, density 1/3, genuinely admissible when 3 | N) with the residue of the step s mod 3 randomised. Local consistency plus Fourier positivity cannot tell this from a real pair.

**3.3 Lasserre-type SDP (`numerics_sdp.py`, NUMERICAL).** Add to 3.2 (ℤ/N) the localizing matrices L_X = E[1_X(u) v vᵀ], v = (1, 1_Y(u+s))_{s,Y}, for X ∈ {A, B, O}.
- The feasible set in α is not an interval: with R̂(0) = vvᵀ the SDP partly detects that N·α is an integer. So we scan α = k/N.

| N (prime) | 7 | 11 | 13 | 17 | 19 | 23 | 29 | 31 | 37 | 41 |
|---|---|---|---|---|---|---|---|---|---|---|
| SDP: largest feasible k | 1 | 2 | 3 | 4 | 4 | 5 | 7 | 7 | 9 | 10 |
| exact pure optimum | 1 | 2 | 2 | 3 | 3 | 4 | 5 | 5 | 6 | — |
| ⌊N/4⌋ | 1 | 2 | 3 | 4 | 4 | 5 | 7 | 7 | 9 | 10 |

(For N = 8, 10, 14, 16 the SDP gives 2, 2, 3, 4.)
- The SDP tracks ⌊p/4⌋, the Kneser ceiling, not the truth ≈ p/6. It is a valid relaxation for each fixed p. But a certificate for 𝕋 would need an analytic dual uniform in p, and the target it would certify is ≥ 1/4.
- **Verdict (NUMERICAL + HEURISTIC):** at this level, LP/SDP/Fourier methods reproduce exactly the information of the Kneser chain (1/4), as the measure-inequality LP did for Problem B (`conjecture_b_prime.md` Prop. 2.4). By Proposition 1 nothing below 1/5 is possible for one pair without solving σ₁ < 1/5.
- Higher Lasserre levels were not tried (cost ~N⁴).

**3.4 Does the comb u·[0,k) (2u = 3) saturate the relaxation? No (NUMERICAL).** This was checked at the team lead's request (tmap barrier of `sumset-dilate-disjointness-count`).
- The comb is a *genuine* admissible set of density ≈ 1/6. In ℤ/29, A = 16·[0,5) gives admissible translate pairs (A, A+d) for d = 1, 14, 15, 28. Being genuine, it is feasible for every relaxation, but it sits at 1/6, not at the relaxation value.
- The comb is the barrier for the *measure count* (Kneser chain), because a third of the group is holes in the comb A+A, invisible to counting. It is not the object that saturates LP/SDP.
- The SDP optimum at p = 29, k = 7 (α = 0.2414) is **spectrally flat**: f ≡ 0.0517 < α² = 0.0583 off 0, g ≡ 0.0603 > α², and f̂ ± ĝ constant on k ≠ 0. That is a "pseudo-random" pair, anti-correlated within a colour and positively correlated between the colours. There is no large Fourier coefficient and no comb/Bohr structure at all. The level-3 LP pseudo-solution (1/3, §3.2) is flat as well.
- **The barriers therefore differ.** Measure counting is fooled by structured combs (rank-one Bohr sets with holes in A+A). Moment relaxations are fooled by unstructured flat pseudo-distributions.
- **Cut-off conditions.** All six words (including the e-patterns ABA and BAB, i.e. 121 and 212) are *already* in the relaxation, because the pair problem of LD*(3,1) is exactly those six. So "add e-patterns" is not available for a single pair. Cutting off flat pseudo-solutions needs a non-local inequality that sets with flat spectrum violate. In the computed range only Kneser-type sumset lower bounds (m(A+B) ≥ α+β, not moment-expressible) do this, and they stop at 1/4. Below 1/4 this needs the 3k−4/stability input of §2, and below 1/5 additionally the 5-colour partition (Proposition 1).

## 4. Exact optima (NUMERICAL; `numerics_exact.py`, `numerics_extremal.py`)

Slack-cell model: forbidden i + k − 2j ∈ {−1, 0, 1} mod N for every non-constant word. Every solution is a genuine pair on 𝕋, and sup_N value/N = sup_𝕋 (Theorem B argument, verbatim for pairs). CP-SAT with 4 workers; every status OPTIMAL; every witness re-checked by direct enumeration.

**Max min(\|A\|, \|B\|)** = ⌊N/6⌋ for N = 6, 12, 13, 17, 18, 19, 23, 24, 25, 29, 30 (agrees with `pairp2`, 6 ≤ N ≤ 94).

**All optimal pairs** up to translation, reflection and swap:
- **6 | N** (N = 12, 18, 24, 30): every optimum is a translate pair B = A + t. Each is either the interval pair [0, N/6), [N/3, N/2), or a pull-back of it under x ↦ mx (N = 12: m = 2; 18: m = 3; 24: m = 2, 4; 30: m = 5).
  - Rigidity: at the extremal density there is no non-translate pair. The pair optimum is the Problem B / LD(3,1) optimum.
- **N ≢ 0 mod 6** (13, 17, 19, 23, 25, 29): 1–8 classes. Non-translates appear only when ⌊N/6⌋ < N/6 has slack (e.g. N = 29: A = [0, 4), B = {9, 10, 11, 13}).

**Max \|A\| + \|B\|** is N (B = ∅). With both non-empty it is ⌊N/3⌋ for N = 13, 16, 17, 19, 20, 22, 23, 24, 25, 26, 29, 30, 31, 32, 36, 37, 40, 42 (18 values; an earlier version said 23).
- **Correction (referee, exact SAT):** N = 15 gives **4** and N = 21 gives **6**, against ⌊N/3⌋ = 5 and 7. N = 14 and 18 agree with ⌊N/3⌋. So ⌊N/3⌋ is an upper bound in every tested case but is not always attained; both deficits are at N ≡ 3 (mod 6). Larger N ≡ 3 (mod 6) were not tested.
- The optimum is often very unbalanced (N = 42: |A| = 13, |B| = 1).
- **Pareto frontier** max |B| given |A| ≥ a:

| N | max |B| for a = 1, 2, 3, … |
|---|---|
| 20 | 5, 4, 3, 2, 1, 0 |
| 24 | 6, 5, 4, 4, 2, 1, 0 |
| 25 | 6, 5, 4, 4, 2, 1, 0 |
| 30 | 9, 7, 6, 5, 5, 3, 2, 1, 1, 0 |
| 36 | 11, 9, 7, 7, 6, 6, 4, 2, 2, 1, 1, 0 |

- So α + β = 1/3 is reached at the balanced point and at the degenerate end, with dips in between (the frontier is not concave).
- |A| ≥ N/3 forces B = ∅.

**Conjecture (HEURISTIC, from the data).** On 𝕋, if A and B are both non-null then α + β ≤ 1/3. It implies Conjecture B′ (B = E + d gives 2m(E) ≤ 1/3).

For B tiny the condition reduces essentially to A ∩ T_b(A) = ∅ with T_b(y) = 2y − b, plus 2b ∉ A + A. Here T_b is the doubling map, which is exact. So α ≤ 1/2 is trivial, and 1/3 (A an arc of length 1/3) is the observed value.

**Pure ℤ/N** (no slack; `pure min`):
- 4 | N gives N/4 (N = 8, 16, 20, 28, 32, 40); 5 | N gives N/5 (10, 25, 35); 3 | N gives N/3 (coset pair).
- Primes: ⌊p/6⌋ for p ≡ 1 mod 6, and (p+1)/6 for p ≡ 5 mod 6 (11, 17, 23, 29).
- Only primes, or the slack model, are meaningful for 𝕋.

## 5. Reproduction

```
P=<venv>/bin/python   # numpy scipy highspy ortools cvxpy
nice -n 10 $P numerics_exact.py slack min 12 13 17 18 19 23 24 25 29 30
nice -n 10 $P numerics_exact.py slack sum1 13 16 17 19 22 23 26 29 31 32 37 40 42
nice -n 10 $P numerics_exact.py slack front 20 24 25 30 36
nice -n 10 $P numerics_exact.py pure min 7 8 10 11 13 14 16 17 19 20 22 23 25 26 28 29 31 32 34 35 37 38 40
nice -n 10 $P numerics_extremal.py 12 13 17 18 19 23 24 25 29 30
nice -n 10 $P numerics_lp.py 6 8 10 12 --triples all            # torus-grid mode: 1/2
nice -n 10 $P numerics_lp.py 7 11 13 --triples all --mode zn    # Z/N: 1/3
nice -n 10 $P numerics_sdp.py 7 8 10 11 13 14 16 17             # SDP scan
nice -n 10 $P numerics_sdp.py 19 23 29 31 37 41 --kmin 0.15 --kmax 0.30
```

## 6. How the technique map (tmap) helped

**Useful queries.**
- `tmap search "upper bound density of pair of sets on circle avoiding 3-term patterns" --goal upper-bound` immediately surfaced `sumset-dilate-disjointness-count` with its 1/4 barrier, and `discretisation-at-prime-resolution`. The latter says only non-strict bounds transfer, which is exactly what Theorem 3 had to work around.
- `tmap barriers "Fourier LP Delsarte relaxation ..."` gave the two key warnings before any computation: `lp-duality-certificates` (LP of measure inequalities stuck at exactly 1/4) and `fourier-l2-counting` (four zeros give only 1/2). Both were confirmed and extended to pairs here (1/2 at level 2, 1/3 at local level 3 in ℤ/N, ≈ 1/4 for the SDP).
- The stability query found `stability-inverse-theorems` and `continuous-3k-4`, which led directly to Theorem 3, with Tao's theorem as the right tool in the near-equality regime.
- `lossless-character-pullback` supplied the pull-back invariance used in step 5.

**Чего не хватило в карте (what was missing, with concrete entry proposals).**
- No entry for **Lasserre / Sherali–Adams hierarchies with translation symmetry** (flag algebras is the closest). Worth adding with the barrier observed here: the local level-3 LP is fooled by finite-group coset pseudo-solutions, and grid-restricted relaxations are fooled by periodic pull-backs.
- No entry or barrier for **"the generalised problem contains the open special case"**: a reduction check (is the target at least as hard as a known open problem?) should be a first-step heuristic. Proposition 1 would have saved the whole SDP exploration as a route to 1/5.
- Search is slow (~1 min, ~4 GB per call, embedder load). Batching queries in one background call worked well.
- Concrete proposals:
  1. **New technique `translation-invariant-moment-hierarchy`** (Sherali–Adams / Lasserre on ℤ/N with translation symmetry: variables P_{s,t}(xyz), localizing L_X, Fourier positivity of the matrix autocorrelation). Barriers:
     - level 2 is blind to 3-term patterns (random pseudo-solution, 1/2);
     - level-3 local LP is fooled by ℤ/3-coset pseudo-solutions (1/3);
     - the localizing SDP reaches only the Kneser ceiling ⌊p/4⌋ via spectrally flat pseudo-solutions;
     - restricting a 𝕋-relaxation to a grid is fooled by 1/N-periodic pull-backs (1/2).
     Related: lp-duality-certificates, flag-algebras, fourier-l2-counting.
  2. **New heuristic/barrier entry `generalisation-contains-open-case`**: before attacking a generalised problem, check whether a special case (here B = A + d gives Problem B) is a known open problem. Example: Proposition 1.
  3. **Example for `stability-inverse-theorems`**: "strict sup < extremal ceiling via Tao inverse Kneser (Thm 1.5) + compactness of arcs + L¹-continuity of pattern counts" (Theorem 3), with the remark that the constant is ineffective.
  4. **Barrier note for `sumset-dilate-disjointness-count`**: distinguish *counting* barriers (structured combs u·[0,k)) from *moment-relaxation* barriers (flat pseudo-distributions). The comb does not saturate the SDP (§3.4).
  5. **`ultrapower-limit-group-attainment`**: cross-link to item 3 as the alternative when the limit group is not 𝕋; note that for pairs the limit group may be the 2-adic solenoid. There doubling is an automorphism and the ½-periodic descent argument fails.
  6. **Case entry `erdos-436-ldstar-pairs`** recording the pair-sum conjecture α + β ≤ 1/3 (both non-null), with data N ≤ 42.
