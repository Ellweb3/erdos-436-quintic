# LD*(3,1) pairs: the 3k−4 route for distinct sets A + B

Scope: the open item of `non_ld.md` §5 (Props. 5.3, 5.4). One colour of a run-free LD*(3,1) on 𝕋 is a pair (A, B) of subsets of 𝕋 (A = c₁⁻¹(j), B = c₂⁻¹(j)) with α = m(A), β = m(B), satisfying the six non-constant patterns. Balance forces α = β = 1/5. This note is the pair analogue of `freiman_circle.md` (Thm 4.2 and Thm 4.4).

Labels: **PROVED** (complete proof here; refereed results of other notes are cited by name), **CITED** (checked against the arXiv text with `pdftotext`, or the LaTeX source where stated), **NUMERICAL**, **HEURISTIC**.

**Refereed 2026-12-10** (`REVIEW.md` §1). Must-fixes 4, 5, 6 and 9 are applied below: the ratio-uniform effective bound min(α, β) ≤ 0.24449 (Cor. 1), the two gaps of Theorem 1 (relabelling, λ′ → 1), the Candela–de Roton / Jing–Meng rows marked "not re-checked by referee", and the notation (W1–W4; q_i for the agreement measures, σ₁ only for the Problem B supremum).

Scripts: `scripts/ld_star_pairs/route3k4_constants.py` (constants, raw output in `RESULTS_route3k4_constants.txt`) and `scripts/ld_star_pairs/route3k4_lemma_p.py` (exhaustive check of Lemma P, output in `RESULTS_route3k4_lemma_p.txt`). Total compute is under 15 minutes on one core.

---

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | Literature: for A ≠ B in ℤ/p the strong 3k−4 conclusion (P_A, P_B, P_{A+B} with a common difference) is proved for \|A+B\| ≤ \|A\| + 1.0527\|B\| − 3 (any size ratio, \|A+B\| ≤ p − 9(r+3)) and, for \|B\| ≥ 0.731\|A\|, for \|A+B\| ≤ \|A\| + (1+a)\|B\| − 3 with a density-dependent a. At density 1/5 with \|A\| ≈ \|B\| this gives **a = 0.11850**. (Literature remark, not re-checked by the referee: on 𝕋 nothing usable seems to exist for A ≠ B at density 1/5) | **CITED** (§2; Grynkiewicz rows verified by referee) |
| 2 | **Lemma P (ℤ/p).** If A, B avoid x + w − 2y = 0 for the patterns W1 (A+B)−2A, W2 (A+B)−2B, W4 (B+B)−2A, and lie in APs of a common difference with excess r ≤ (min(\|A\|,\|B\|) − 5)/2, then **3(\|A\| + \|B\|) ≤ p + 3** | **PROVED** (§3); exhaustive check p ≤ 31 (**NUMERICAL**) |
| 3 | **Lemma D.** The cell discretisation of `freiman_circle.md` Lemma 4.1 works for pairs and the six patterns | **PROVED** (§4) |
| 4 | **Theorem 1 (unconditional).** A pattern-free pair on 𝕋 with α ≥ β, α + β > 1/3 has o_A + o_B ≥ 3α + (3+a)β − 1, where o_X = m(X ∩ (X+½)) and a = a(α, β/α) ≥ 0.0527 | **PROVED** (§5) |
| 5 | **Corollary 1.** Balanced pairs (α = β = μ): **μ ≤ μ** = 0.244487** (root of μ(4 + a(μ)) = 1). **Every** pattern-free pair has **min(α, β) ≤ 0.24449** (effective, uniform in the ratio). For ratio λ = β/α ≥ λ₀ > 0 the mean (α+β)/2 is bounded by an explicit constant < 1/4 (table §5); as λ → 0 the bound on the mean tends to 1/4 | **PROVED** |
| 6 | **Corollary 2 (LD*(3,1)).** Every colour of a run-free LD*(3,1) on 𝕋 has o_A + o_B ≥ (1 + 0.11850)/5 = **0.22370** (Prop. 5.4 gave 1/5). Summed over colours: q₁ + q₂ ≥ **1.11850** (was 1), where q_i := m{c_i(z) = c_i(z+½)} | **PROVED** |
| 7 | **Theorem 2 (conditional).** Assume the pair 3k−4 conjecture (Grynkiewicz Conj. 1.2) for \|A+B\| ≤ \|A\| + 1.5\|B\| − 3. Then o_A + o_B ≥ 3α + 3.5β − 1. Hence balanced μ ≤ **2/9**, and each LD*(3,1) colour has o_A + o_B ≥ **3/10** | **PROVED** (conditional) |
| 8 | The full Conj. 1.2 (constant 1 instead of 1/2) would exclude LD*(3,1) on 𝕋, **if** Lemma P were extended to excess r ≤ min(\|A\|,\|B\|) − 3. The missing case is the "nested" configuration (B ≈ A + p/2 after normalisation) | **HEURISTIC** / open (§6) |
| 9 | **Not achieved:** an unconditional exclusion of LD*(3,1); a bound on the **mean** (α+β)/2 below 1/4 that is uniform over all ratios β/α. (The **min** is uniformly bounded: min(α, β) ≤ 0.24449, item 5) | open |

**Bottom line.**
- The pair problem has a clean finishing lemma, like the single-set case. Lemma P says that the strong 3k−4 structure plus three of the four patterns force mean density ≤ 1/6. This is simpler than Lemma 3.1 of `freiman_circle.md`, because here the twist lives in the ℤ/3 coordinate and the torus coordinate of the forbidden value is 0.
- The best ℤ/p pair theorem at density 1/5 is Grynkiewicz 2024/25, Thm 3.3, with a = 0.1185. That is weaker than CGG's 0.19 for A = A, so the unconditional gain is modest: 1/4 → **0.24449** for balanced pairs, and o_A + o_B ≥ 0.2237 for each LD*(3,1) colour.
- Conditionally, the full exclusion of LD*(3,1) is reduced to the pair 3k−4 conjecture **plus** one missing combinatorial case (the nested half-shift configuration with excess r ∈ [k/2, k]).

---

## 1. Setting (from `non_ld.md` §5)

The six non-constant words of {1,2}³ (fibre of x, y, w with x + w = 2y) give four conditions on a colour (A, B). They hold for density points, by the pointwise lemma (`problem_b.md` Lemma 1; its proof is verbatim for three different sets X, Y, Z and T_{X,Y,Z}(0) = ∫∫ 1_X(x) 1_Y(y) 1_Z(2y − x) dx dy).

| class | words | midpoint y | endpoints {x, w} | condition (essential sets) |
|---|---|---|---|---|
| W1 | 112, 211 | A | A, B | (A ⊕ B) ∩ 2·A = ∅ |
| W2 | 122, 221 | B | A, B | (A ⊕ B) ∩ 2·B = ∅ |
| W3 | 121 | B | A, A | (A ⊕ A) ∩ 2·B = ∅ |
| W4 | 212 | A | B, B | (B ⊕ B) ∩ 2·A = ∅ |

(Class names W1–W4 as in `route_structure.md` §1, used in all three notes.)

Here X ⊕ Y = {1_X * 1_Y > 0} and 2·X = D(X′) for a σ-compact X′ ⊂ X° of full measure. All four conditions are symmetric under A ↔ B. The last one with x = w gives A ∩ (B + {0, ½}) null.

Write S := A ⊕ B and o_X := m(X ∩ (X+½)), so m(2·X) = 2m(X) − o_X on 𝕋.

**Prop. 5.4 of `non_ld.md` (refereed CORRECT).** S, 2·A, 2·B are pairwise essentially disjoint, so

  m(S) ≤ 1 − (2α − o_A) − (2β − o_B).   (1.1)

In particular m(S) ≤ 1 − α − β.

**Discrete form.** On cells of ℤ/N the patterns become "no a + c − 2b ∈ {−1, 0, 1}" with (a, b, c) in the corresponding sets (`non_ld.md` §5.5). In ℤ/p, after the affine normalisation x ↦ q⁻¹(x − x₀), the slack set {−1, 0, 1} becomes {−s, 0, s}. **Only the value 0 is used below**, and 0 is preserved by every affine normalisation. This is the key simplification compared with `freiman_circle.md` Lemma 3.1, where the forbidden values δ, 2δ move to q⁻¹δ.

**Lossless pull-back for pairs (PROVED).** For A′, B′ ⊂ 𝕋, put A = D⁻¹A′, B = D⁻¹B′. Then T_{D⁻¹X, D⁻¹Y, D⁻¹Z}(0) = T_{X,Y,Z}(0), because (x, y) ↦ (2x, 2y) preserves Haar measure on 𝕋² and D(2y − x) = 2Dy − Dx. So (A, B) is pattern-free iff (A′, B′) is, with the same measures. The descent (A, B) ↦ (D(A), D(B)) is available only when **both** sets are ½-periodic.

---

## 2. Literature: 3k−4 for A + B with A ≠ B (CITED)

Sources were read in full text from arXiv: `pdftotext` of 2402.15028v1, 1709.04501, 2609.27322, 1909.07967, and the LaTeX source of 2402.15028 for the formulas of Thm 3.3.

Notation: |A| ≥ |B|, |A+B| = |A| + |B| + r, C = −(G ∖ (A+B)). "Strong conclusion" means APs P_A ⊇ A, P_B ⊇ B, P_C ⊇ C with a common difference and |P_X| ≤ |X| + r + 1. That is equivalent to P_{A+B} ⊆ A+B of length ≥ |A| + |B| − 1 with the same difference.

| Source | Setting | Hypotheses | Conclusion | Usable at α = β = 1/5? |
|---|---|---|---|---|
| Grynkiewicz, arXiv:2402.15028, **Thm 1.1** (3k−4 in ℤ; Freiman, Lev–Smeliansky, Stanchescu; collected in his book) | ℤ | \|A+B\| ≤ \|A\| + 2\|B\| − 3 − δ (δ = 1 iff A is a translate of B) | P_A, P_B, P_{A+B} of difference gcd(A−A+B−B), \|P_X\| ≤ \|A\|+r+1, \|P_{A+B}\| ≥ \|A\|+\|B\|−1 | used inside Lemma P (integer sets) |
| same, **Conj. 1.2** | ℤ/p | A+B ≠ G, \|A+B\| ≤ min(\|A\| + 2\|B\| − 3 − δ_B, p − r − 3 − δ_C) | strong conclusion | the conjecture |
| same, **Thm 1.3** | ℤ/p | \|A+B\| ≤ min(\|A\| + 1.0527\|B\| − 3, p − 9(r+3)), **no ratio condition** | strong conclusion | yes, a = 0.0527 |
| same, **Thm 1.4** | ℤ/p | \|A+B\| ≤ min(\|A\| + 1.01\|B\| − 3, p − r − 3) | strong conclusion | yes, a = 0.01 (weaker here) |
| same, **Thm 3.3** | ℤ/p | a ∈ (0, 0.212], λ ∈ [0.731, 1], \|A+B\| ≤ \|A\| + (1+a)\|B\| − 3, λ\|A\| ≤ \|B\| ≤ \|A\| ≤ min(c₁(a), c_λ(a))·p, with c₁, c_λ explicit rational functions | strong conclusion | **yes: a(1/5) = 0.118502** at λ = 1 (`route3k4_constants.py`) |
| same, **Cor. 3.4** | ℤ/p | e.g. \|A+B\| ≤ \|A\| + 1.105\|B\| − 3 and (4/5)\|A\| ≤ \|B\| ≤ \|A\| ≤ p/5 | strong conclusion | sanity check of our c₁, c_λ: reproduced (min(c₁, c_{0.8})(0.105) = 0.2034 ≥ 1/5; (1/9, 0.8484) gives 0.21216 = 1963/9253) |
| same, intro (*secondary*): book Ch. 19; Huicochea | ℤ/p | \|A+B\| ≤ \|A\| + 1.05\|B\| − 3 with \|A+B\| ≤ 0.0044p; or 1.03 with \|A\| < 0.0045p | AP cover | no (density) |
| Candela–de Roton, Q. J. Math. 70 (2019), arXiv:1709.04501, **Thm 1.5** (*not re-checked by referee*) | 𝕋, two sets | µ(A+B) = µ(A)+µ(B)+ρ < ½(1 + µ(A) + µ(B)), ρ < µ(B) ≤ µ(A), **ρ < 3.1·10⁻¹⁵⁴⁹** | n·A ⊂ I, n·B ⊂ J, K ⊂ n·(A+B), µ(I) ≤ µ(A)+ρ, µ(J) ≤ µ(B)+ρ, µ(K) ≥ µ(A)+µ(B) | no (doubling 2 + 10⁻¹⁵⁴⁹) |
| Jing–Meng, arXiv:2609.27322, **Thm 1.1** (*not re-checked by referee*) | compact connected abelian G, **A ≠ B** | 0 < τ⁻¹µ(A) ≤ µ(B) ≤ µ(A) ≤ η_τ (**inexplicit**), µ(A+B) < µ(A) + 2µ(B) | A ⊂ χ⁻¹(I), B ⊂ χ⁻¹(J), µ(I) ≤ µ(A+B) − µ(B), µ(J) ≤ µ(A+B) − µ(A) (weak form) | no (density inexplicit, weak conclusion) |
| Bilu 1998 Thm 1.4 (*secondary*, via CdR Remark 2.18); Christ–Iliopoulou, Tao (via `freiman_circle.md` §2) | 𝕋^d / compact connected | small density, or doubling 2 + δ₀ (inexplicit) | rank-one Bohr structure | no |
| Candela–González-Sánchez–Grynkiewicz, arXiv:1909.07967, Thms 1.3, 1.4 | ℤ/p | **A = B only** | strong conclusion | not applicable to pairs |

**Answer to the literature question.**
- The only explicit ℤ/p results for A ≠ B at density ≈ 1/5 are Grynkiewicz's Thms 1.3, 1.4 and 3.3. The best at α = β = 1/5 is Thm 3.3 with a = 0.11850. That is about 60% of the single-set constant 0.18997 (CGG Thm 1.4).
- On 𝕋 there is nothing at density 1/5 for A ≠ B (literature remark by the author, not re-checked by the referee: Candela–de Roton needs doubling 2 + 10⁻¹⁵⁴⁹; Jing–Meng needs inexplicit small measure). So the transfer must go through ℤ/p, as in `freiman_circle.md`.
- Grynkiewicz's survey (§1 of 2402.15028) states that before his paper there were no tangible-constant results for general A + B without size-ratio constraints.
- Candela–Serra–Spiegel (JTNB 2020) is quoted there for A = B only; I did not find an A ≠ B version.
- Search was not exhaustive for 2025–26. The Jing–Meng paper is the only 2026 hit, and it is weak-form and small-density.

**Formulas (Thm 3.3, copied from the LaTeX source).**
- c₁(a) = (5 − 18a − 24a² − 8a³)/(14 − 9a − 24a² − 8a³).
- c_λ(a) = [−4 − (1+12a)λ + 3(5 + a − 4a²)λ² + (−1 + 3a − 4a³)λ³ − 4(1+a)³λ⁴] / [−4 + 11λ² + 11λ³ − 4λ⁵ − 3aλ(4 − 5λ² + 4λ⁴) − 12a²(λ² + λ⁵) − 4a³(λ³ + λ⁵)].
- At λ = 1 the two bounds coincide, c₁(a) = c_{λ=1}(a) (numerically equal; `RESULTS_route3k4_constants.txt`).
- Define a(μ, λ) := sup{a ≤ 0.212 : μ < min(c₁(a), c_λ(a))} and a(μ) := a(μ, 1). Values: a(1/6) = 0.1376, a(1/5) = 0.11850, a(0.22) = 0.1062, a(0.24) = 0.0932, a(1/4) = 0.0865.

---

## 3. Lemma P: the pair finishing lemma in ℤ/p (PROVED)

**Lemma P.** Let p be an odd prime, A, B ⊂ ℤ/p nonempty with k_A = |A|, k_B = |B|, and suppose:
1. (patterns, value 0 only) 0 ∉ (A+B) − 2·A, 0 ∉ (A+B) − 2·B, 0 ∉ (B+B) − 2·A;
2. there are APs P_A ⊇ A, P_B ⊇ B with a common difference q ≠ 0 and |P_X| ≤ k_X + r + 1 for X ∈ {A, B};
3. r ≥ −1 and min(k_A, k_B) ≥ 2r + 5;
4. 2k_A − 1, 2k_B − 1, k_A + k_B − 1 ≤ p.

Then **3(k_A + k_B) ≤ p + 3**.

*Proof.*
1. **Normalise.** Apply x ↦ q⁻¹x and a translation. Condition 1 is invariant: a common translation by t maps x + w − 2y to itself, and the dilation maps 0 to 0. Now A ⊂ {0, …, ℓ_A − 1} as residues, with 0 and ℓ_A − 1 in A (shrink P_A to the hull, ℓ_A ≤ k_A + r + 1). Similarly B ⊂ {t, …, t + ℓ_B − 1} with both ends in B. Regard A and B as these sets of integers.
2. **Gaps.** Consecutive elements of A differ by at most ℓ_A − k_A + 1 ≤ r + 2, and the same holds for B.
3. **gcd = 1.** If gcd(A − A) = d ≥ 2, then k_A ≤ (ℓ_A − 1)/d + 1 ≤ (k_A + r + 2)/2, so k_A ≤ r + 2, contradicting 3. So gcd(A − A) = gcd(B − B) = 1.
4. **Integer 3k−4 (Grynkiewicz Thm 1.1, CITED).**
   - As integer sets, |A + A| ≤ 2ℓ_A − 1 ≤ 2k_A + 2r + 1 ≤ 3k_A − 4 by 3. So there is an integer interval P_{2A} ⊆ A + A of length ≥ 2k_A − 1. Similarly P_{2B} ⊆ B + B of length ≥ 2k_B − 1.
   - Say k_A ≥ k_B. Then |A + B| ≤ ℓ_A + ℓ_B − 1 ≤ k_A + k_B + 2r + 1 ≤ k_A + 2k_B − 4. So there is an integer interval K ⊆ A + B of length ≥ k_A + k_B − 1.
   - All differences are 1 by step 3.
   - Reduced mod p, K, P_{2A}, P_{2B} are intervals of ℤ/p of the same lengths (by 4), contained in the ℤ/p sumsets.
5. **Covering.** For a < a′ consecutive in A, the integer intervals K − 2a and K − 2a′ overlap or abut, because 2(a′ − a) ≤ 2r + 4 ≤ |K| (by 3). Hence K − 2·A ⊇ [k₁ − 2(ℓ_A − 1), k₂] =: U, where K = [k₁, k₂].
   - By 1, no element of U is ≡ 0 (mod p). If |U| ≥ p this is impossible, so |U| < p.
   - "0 ∉ U mod p" says exactly that K is disjoint (mod p) from the residues of I_A := {0, …, 2ℓ_A − 2}.
   - In the same way, (A+B) − 2·B ∌ 0 gives K ∩ I_B = ∅ with I_B := {2t, …, 2t + 2ℓ_B − 2}. And (B+B) − 2·A ∌ 0, applied to P_{2B} (|P_{2B}| ≥ 2k_B − 1 ≥ 2r + 4), gives P_{2B} ∩ I_A = ∅.
6. **Disjointness.** P_{2A} ⊆ A + A ⊆ I_A and P_{2B} ⊆ I_B as residues. Hence K ∩ P_{2A} ⊆ K ∩ I_A = ∅, K ∩ P_{2B} ⊆ K ∩ I_B = ∅ and P_{2A} ∩ P_{2B} ⊆ I_A ∩ P_{2B} = ∅. Three pairwise disjoint subsets of ℤ/p give (k_A + k_B − 1) + (2k_A − 1) + (2k_B − 1) ≤ p. ∎

**Remarks.**
- Only three of the four patterns are used: W1, W2, W4 (not W3 = (A+A) − 2·B). By symmetry, either of 121, 212 suffices.
- The bound is sharp: the LD(3,1) arc pair A = [0, p/6), B = A + p/3 gives equality up to O(1).
- Compared with `freiman_circle.md` Lemma 3.1 (6k ≤ p + 3 for one set and twists δ, 2δ), there is no case split on ‖q⁻¹δ‖, because the forbidden value is 0.

**NUMERICAL check** (`route3k4_lemma_p.py`, `RESULTS_route3k4_lemma_p.txt`). The search is exhaustive over A ⊂ [0, ℓ_A), B ⊂ t + [0, ℓ_B) mod p with at most 2 holes in each hull, all four patterns at value 0, and min(k) ≥ 2r + 5. For p ∈ {11, 13, 17, 19, 23, 29, 31} there are no violations, and the maximum of k_A + k_B is 6, 7, 8, 10, 11 for p = 17, 19, 23, 29, 31, which is ⌊(p+3)/3⌋ (sharpness).

## 4. Lemma D: discretisation for pairs (PROVED)

**Lemma D.** Let (A, B) be a pattern-free pair on 𝕋 with α, β > 0, and S = A ⊕ B. For every ε > 0 and every prime p ≥ p₀(A, B, ε) there are J_A, J_B ⊂ ℤ/p such that:
- |J_X| ∈ [(m(X) − ε)p, (m(X) + ε)p] for X ∈ {A, B};
- |J_A + J_B| ≤ (m(S) + ε)p;
- for each of the six words, no cell triple (i, j, k) from the corresponding sets has i + k − 2j ∈ {−1, 0, 1}.

*Proof.* As `freiman_circle.md` Lemma 4.1 and `problem_b.md` Theorem B.
1. Take compact K_A ⊂ A°, K_B ⊂ B° with m(K_X) > m(X) − ε.
2. For each word (X, Y, Z) the compact set K_X + K_Z − 2K_Y misses 0, by the pointwise lemma. So it lies at distance ≥ 6η > 0 from 0. For 6/p < 6η, the cell sets J_X (cells of side 1/p meeting K_X) satisfy the slack condition, by the exact criterion of `problem_b.md` §3 with δ = 0.
3. Sumset: cell i + j lies within 2/p of K_A + K_B ⊂ A° + B° ⊂ S (the sumset half of `problem_b.md` Lemma 1, verbatim for two sets). So |J_A + J_B|/p ≤ m(N_{3/p}(K_A + K_B)), which tends to m(K_A + K_B) ≤ m(S).
4. Sizes: as in Lemma 4.1. ∎

## 5. Theorem 1 (unconditional, PROVED)

Say a ∈ (0, 1/2) is **usable** for (α, β), where α ≥ β > 0, if either
- (i) a ≤ 0.0527; or
- (ii) λ := β/α > 0.731 and α < min(c₁(a), c_{λ′}(a)) for some λ′ ∈ [0.731, λ), i.e. a < a(α, λ′).

**Theorem 1.** Let (A, B) be a pattern-free pair on 𝕋 with α ≥ β > 0 and α + β > 1/3. Then for every usable a,

  m(A ⊕ B) ≥ α + (1 + a)β,  and hence, by (1.1),  o_A + o_B ≥ 3α + (3 + a)β − 1.   (5.1)

*Proof.*
1. **Setup.** Suppose m(S) < α + (1+a)β − 5η with η > 0. Apply Lemma D with ε ≪ η and p large. Relabel so that |J_A| ≥ |J_B|. This is harmless: the hypotheses of Lemma P and the four pattern classes are symmetric under A ↔ B. If α > β, then |J_A| ≥ |J_B| for small ε and no relabelling is needed. If α = β and |J_B| > |J_A|, swap the roles. The hypothesis of Thm 1.3/3.3 reads |J_A + J_B| ≤ (larger) + (1+a)(smaller) − 3, and the swap changes the right-hand side by at most a(|J_B| − |J_A|) ≤ 2aεp, which ε ≪ η absorbs in step 2.
2. **Small sumset.** |J_A + J_B| ≤ (m(S) + ε)p ≤ |J_A| + (1+a)|J_B| − 3 for large p.
3. **Case (i): Grynkiewicz Thm 1.3.** It is enough to check the density hypothesis |J_A + J_B| ≤ p − 9(r + 3).
   - Here r ≤ (aβ + 3ε)p.
   - So |J_A + J_B| + 9r + 27 ≤ (α + β + 10aβ + O(ε))p + 27 < p, using α + β ≤ ½ (Prop. 5.4), β ≤ ¼ and 10a ≤ 0.527.
   - J_A + J_B ≠ G holds as well.
4. **Case (ii): Grynkiewicz Thm 3.3**, with parameters (a, λ′).
   - |J_B| ≥ λ′|J_A| for small ε, since λ′ < λ.
   - |J_A| ≤ (α + ε)p ≤ min(c₁(a), c_{λ′}(a))p for small ε, since the inequality is strict.
   - **λ = 1 (balanced pairs).** Here λ′ < 1 is forced, while Cor. 2 uses a(1/5) = a(1/5, 1). No limit argument is needed: c_{λ′}(a) ≥ c₁(a) for λ′ ∈ [0.9, 1) in the relevant range of a (e.g. c_{0.91}(0.1185) = 0.2084 > c₁(0.1185)), so min(c₁, c_{λ′}) = c₁ there and a(1/5, λ′) = a(1/5) = 0.1185019 exactly (referee check at λ′ = 0.9, 0.99, 0.999, 0.9999; NUMERICAL evaluation of the explicit rational functions).
5. **Strong conclusion.** Either way, J_A and J_B lie in APs of a common difference with excess r, and r ≤ a|J_B| − 3 ≤ (|J_B| − 5)/2, because a < ½ and p is large.
6. **Lemma P.**
   - Its condition 1 holds: the slack set {−1, 0, 1} contains 0.
   - Condition 4 holds since α ≤ ½ − β < ½.
   - It gives 3(|J_A| + |J_B|) ≤ p + 3, so 3(α + β − 2ε) ≤ 1 + 3/p, contradicting α + β > 1/3 for ε small and p large.
7. Let η → 0. The second form of (5.1) follows from (1.1). ∎

**Corollary 1 (mean and min bounds, PROVED).** Since o_A ≤ α and o_B ≤ β, (5.1) gives 2α + (2 + a)β ≤ 1 whenever α + β > 1/3.
- **Balanced pairs** (α = β = μ, the LD*(3,1) case): μ(4 + a(μ)) ≤ 1, hence **μ ≤ μ** = 0.244487** (a(μ**) = 0.090205). The map μ ↦ μ(4 + a(μ)) is increasing on [0.2, 0.25]; this monotonicity is checked **numerically** only, and with it μ** is the exact consequence.
- **Ratio-uniform bound on the smaller set.** For every pattern-free pair, **min(α, β) ≤ 0.24449**. *Proof.* Let α ≥ β (the classes are symmetric). If α + β ≤ 1/3, then β ≤ 1/6. Otherwise, writing α = β/λ with λ = β/α ∈ (0, 1], the inequality 2α + (2 + a)β ≤ 1 gives β ≤ 1/(2/λ + 2 + a) for every a usable for (α, β); at λ = 1 this is β(4 + a) ≤ 1. Maximising the resulting bound on β over the ratio λ = β/α (referee script, 400-point grid in λ) gives sup β ≤ 0.244487, attained at λ = 1; for λ ≤ 0.731 (only a = 0.0527 available) the bound is β ≤ 0.209. The maximisation over λ is NUMERICAL evaluation of explicit formulas. This makes `route_numerics.md` Thm 3 (ineffective c < 1/4) redundant.
- **Ratio λ = β/α** (`RESULTS_route3k4_constants.txt`). Bound on (α+β)/2:

| λ | 0 | 0.1 | 0.25 | 0.5 | 0.731 | 0.8 | 0.9 | 1 |
|---|---|---|---|---|---|---|---|---|
| (α+β)/2 ≤ | 0.25 | 0.24940 | 0.24869 | 0.24782 | 0.24725 | 0.24655 | 0.24531 | **0.24449** |

- For λ < 0.731 only the constant 0.0527 is available. As λ → 0 the bound on the **mean** tends to 1/4. So no bound on the **mean** (α+β)/2 below 1/4, uniform over all ratios, follows from this route. The **min** is uniformly bounded (previous bullet). Unbalanced pairs are irrelevant for LD*(3,1), where α = β = 1/5.

**Corollary 2 (LD*(3,1) colours, PROVED).** In a run-free LD*(3,1) on 𝕋 every colour has α = β = 1/5. Then:
- a(1/5) = 0.118502 is usable (any a < a(1/5), then let a → a(1/5)), so **o_{A_j} + o_{B_j} ≥ (1 + a(1/5))/5 = 0.223700** for every colour j. Prop. 5.4 gave 1/5.
- Summing over j: q₁ + q₂ ≥ **1.118502**, where q_i := m{z : c_i(z) = c_i(z + ½)} (notation of `route_structure.md`; σ₁ is reserved for the Problem B supremum). So each q_i ≥ 0.1185, and on average the colourings agree with their ½-shift on ≥ 0.559 of 𝕋.
- Compare `freiman_circle.md` Cor. 4.3 (single set, ≥ 0.119 per class): the per-set average here is 0.1118.
- Equivalently, in the 3k−4 language: m(A_j ⊕ B_j) ≥ 0.4237 for each colour (Kneser gives 0.4). Together with (1.1) this means m(A_j ⊕ B_j) ∈ [0.4237, 0.6].

**Further inequalities tried (no gain, PROVED remarks).**
- (A ⊕ A) ∪ (A ⊕ B) = A ⊕ (A ∪ B) is disjoint from 2·B, and A ∩ B is null, so (2α + β) + (2β − o_B) ≤ 1. This is implied by (1.1), since o_A ≤ α.
- If A_h := A ∩ (A + ½), then A_h + B ⊂ S is ½-invariant, so it misses 2·A + {0, ½}. This gives 2α + β ≤ 1 at best, again implied.
- The partition constraint (on each pair {z, z+½} the c₁-colours and c₂-colours are disjoint) is consistent with q₁ = q₂ = 1.
- All of these inequalities are pull-back invariant, so by the `conjecture_b_prime.md` Prop. 2.4 mechanism they cannot pass 1/4 alone.

## 6. Theorem 2 (conditional) and what the full conjecture would give

**Hypothesis (Z_½)[I].** For all large primes p and all A, B ⊂ ℤ/p with |A| ≥ |B|, |A|/p and |B|/p in I, A + B ≠ G and

  |A + B| = |A| + |B| + r ≤ min(|A| + (3/2)|B| − 3, p − r − 4),

the strong conclusion holds (P_A, P_B, P_C of a common difference, |P_X| ≤ |X| + r + 1).

This is a special case of Grynkiewicz's Conj. 1.2: 1.5|B| − 3 ≤ 2|B| − 3 − δ_B, and p − r − 4 ≤ p − r − 3 − δ_C. It is proved for 1.0527 (Thm 1.3) and, at |A| ≈ |B| ≈ p/5, for 1.1185 (Thm 3.3).

**Theorem 2 (PROVED, conditional on (Z_½)[I] with I ⊃ [β − ε, α + ε]).** For a pattern-free pair with α ≥ β and α + β > 1/3:

  o_A + o_B ≥ 3α + 3.5β − 1, so 2α + 2.5β ≤ 1.

*Proof.* As Theorem 1, with a = ½ − η.
- Density: |J_A + J_B| + r + 4 ≤ (α + 2β + O(ε))p + 4 < p, since α + 2β ≤ ½ + ¼.
- Lemma P needs r ≤ (k_B − 5)/2. That holds for a < ½ and large p. ∎

**Consequences (conditional).**
- Balanced pairs: **μ ≤ 2/9**.
- LD*(3,1): every colour has **o_A + o_B ≥ 3/10**, and q₁ + q₂ ≥ 3/2. This is still **not** a contradiction.

**Full conjecture (HEURISTIC / open).** Suppose Lemma P held with condition 3 weakened to r ≤ min(k_A, k_B) − 3 (the full 3k−4 range). Then the full Conj. 1.2 would give m(S) ≥ α + 2β, so o_A + o_B ≥ 3α + 4β − 1. At α = β = 1/5 this forces o_A = α and o_B = β, so both A and B are ½-periodic. The lossless pull-back (§1) then gives a pattern-free pair (D(A), D(B)) with the same measures, again ½-periodic, and so on. A and B would be invariant under all dyadic rationals, hence null or co-null (Fourier argument, `conjecture_b_prime.md` §1), which is absurd. So **LD*(3,1) on 𝕋 would not be run-free**. Two remarks:
- The density window needed is only |A|, |B| ≈ p/5 (the descent preserves measures). That is narrower than `freiman_circle.md` Thm 4.4, which needs [1/5, μ*].
- The gap is Lemma P for k/2 ≲ r ≲ k. Sketch of where it stands (not checked to referee standard):
  - Steps 1–5 of the proof of Lemma P work for r ≤ min(k) − 3, using only K. The integer 3k−4 for A + B needs |A + B|_ℤ ≤ k_A + 2k_B − 4, so this already needs a separate argument for the integer sumset. Grynkiewicz's P_C supplies K directly.
  - A and B are still more than half-dense in their hulls, because ℓ_X ≤ 2k_X − 2. A pigeonhole argument gives central intervals X_A ⊂ A + A and X_B ⊂ B + B of lengths 2k_X − 2m_X − 1, where m_X = ℓ_X − k_X.
  - If the hull-doubles I_A, I_B overlap in one end-to-end piece, then |I_A ∩ I_B| ≤ 2m_A + 2m_B + 2, which recovers 3(k_A + k_B) ≤ p + O(1). If they overlap in two pieces, they cover ℤ/p and K = ∅.
  - The remaining **nested case** X_B ⊂ I_A (after normalisation, B ≈ A + p/2) forces k_B ≤ m_A + m_B + O(1), i.e. r ≳ k_B/2. At α = β = 1/5 all the available inequalities are then **tight simultaneously**: m_A = m_B = p/10, and |K| + |I_A| = p. A strict contradiction needs one more input.
  - The continuous model of this configuration (A ⊂ [0, 0.3) with a hole of 0.1, B ⊂ ½ + ([0, 0.1) ∪ [0.2, 0.3))) is killed by 2·A ∩ 2·B = ∅ on 𝕋. In ℤ/p after normalisation, however, that condition only says |2·A ∩ 2·B| = 0 for |A|-element sets, and it loses the doubling. This is the same push-forward loss as in `freiman_circle.md` Remark 1 of §3.

## 7. Where the route stops (honest assessment)

1. **Constants.** The unconditional result is limited by the best A + B constant at density 1/5, a = 0.1185, against CGG's 0.19 for A = A. Doubling 2.12 is far from what is needed (3, i.e. o_A + o_B up to 2/5).
2. **Lemma P range.** Even the full pair conjecture needs Lemma P for excess r up to k. The half-range r ≤ k/2 is what is proved. The nested half-shift configuration is the only obstruction found, and it is exactly tight at 1/5.
3. **Ratio.** For the **min**, the bound is uniform: min(α, β) ≤ 0.24449 for every pair (Cor. 1). For the **mean**, no bound below 1/4 is uniform in β/α: the requested "(α+β)/2 ≤ μ** < 1/4 for all pairs" is **not** proved. It holds for β/α ≥ λ₀ > 0, with the table of §5. Neither is needed for LD*(3,1).
4. **𝕋^D.** Everything is on 𝕋 (K = 𝕋). The slicing reduction of `torus_d2.md` has not been redone for pairs.
5. **5 colours.** Using the partition of 𝕋 × {1,2} gave nothing beyond summing Corollary 2 (q₁ + q₂ ≥ 1.1185). Every per-pair inequality found is pull-back invariant.

## 8. Как помогла карта (tmap)

**Запросы, которые дали полезное:**
- `tmap search "two sets A B on circle, sumset A+B disjoint from dilates 2A 2B, upper bound on density" --area additive-combinatorics` вывел сразу нужную цепочку: `twisted-difference-covering`, `sumset-dilate-disjointness-count`, `discretisation-at-prime-resolution`, `freiman-3k-4`, `continuous-3k-4` и кейс `erdos-436-model-question-and-barriers`. Это и есть скелет §3–§5.
- `tmap show freiman-3k-4`: в Statement есть «Grynkiewicz 2024 for A+B up to |A|+1.01|B|−3». Это указало на arXiv:2402.15028, где при чтении нашлась более сильная Thm 3.3 (a = 0.1185 при плотности 1/5). Её в карте нет.
- `tmap show twisted-difference-covering`: рецепт «длинная AP в A+A, сдвиги на −2a перекрываются при зазорах ≤ r+2» напрямую стал шагом 5 леммы P.
- Барьеры `lossless-character-pullback` и `sumset-dilate-disjointness-count` («системы, инвариантные относительно pull-back, застревают на 1/4») сразу объяснили, почему дополнительные неравенства из §5 ничего не дают. На их проверку ушло меньше времени.
- `tmap show continuous-3k-4` сказал, что на 𝕋 вести перенос нельзя (push-forward с потерей). Это подтвердилось и для пар (§6, nested case).

**Чего в карте не хватило:**
- Нет записи о **3k−4 для различных множеств в ℤ/p** с точными гипотезами: Grynkiewicz Thm 1.3 (1.0527, p − 9(r+3), без ограничения на отношение размеров), Thm 1.4 (1.01, p − r − 3), Thm 3.3 (явные c₁, c_λ, плотностно-зависимое a), Conj. 1.2 с δ_B, δ_C. Сейчас всё это сжато в одну строку внутри `freiman-3k-4`.
- Нет Jing–Meng Thm 1.1 как результата **для A ≠ B** (в `continuous-3k-4` он записан только для A+A).
- Нет записи «**pair / multi-set pattern problems**»: если твист сидит в конечной компоненте (ℤ/3), то в торовой координате запрещено значение 0. Аффинная нормализация его не двигает, и финишная лемма проще (без разбора случаев по ‖q⁻¹δ‖).
- В `lossless-character-pullback` нет оговорки, что для пар спуск требует, чтобы ½-периодическими были **оба** множества (иначе B → D(B) и теряется паттерн (B,A,B)).

**Что стоит добавить:**
1. Новую технику `freiman-3k-4-distinct-sets` (или расширить `freiman-3k-4`): Thms 1.1, 1.3, 1.4, 3.3, Cor 3.4, Conj 1.2 из arXiv:2402.15028 с формулами c₁, c_λ. Барьер: при плотности 1/5 и |A| ≈ |B| только a = 0.1185, а для λ < 0.731 только 0.0527.
2. Пример в `twisted-difference-covering`: «Lemma P (пары, нулевой твист): K, P_{2A}, P_{2B} попарно не пересекаются ⇒ 3(|A|+|B|) ≤ p+3, при r ≤ (min k − 5)/2». Барьер: nested half-shift case при r ∈ [k/2, k].
3. Барьер в `lossless-character-pullback` про пары (см. выше).
4. В `continuous-3k-4`: Jing–Meng для A ≠ B (слабая форма, малая неявная плотность).
5. Обновить кейс `erdos-436-model-question-and-barriers`: LD*(3,1) теперь даёт 0.24449 (сбалансированные пары) и o_A + o_B ≥ 0.2237; условно (пары, константа 1/2) 2/9 и 3/10. Полное исключение упирается в пару «Conj 1.2 + nested case».

Записи `tmap log` (проект `erdos-436-ldstar`):
- worked: `twisted-difference-covering` (Lemma P), `discretisation-at-prime-resolution`;
- partial: `freiman-3k-4`, `sumset-dilate-disjointness-count`;
- idea: `lossless-character-pullback`;
- failed: `kneser-compact` (дополнительные подсчёты мер для пар упираются в 1/4), `continuous-3k-4` (на 𝕋 нет пригодной теоремы для A ≠ B), `twisted-difference-covering` (не удалось расширить Lemma P на r ∈ [k/2, k], nested case).

Новые записи (`tmap new`) не создавались, это решение за ведущим.

Барьер из карты (`sumset-dilate-disjointness-count`, `kneser-compact`: подсчёт мер застревает на 1/4, нужна информация обратного типа) подтвердился и для пар. Все неравенства подсчёта из §5 следуют из Prop. 5.4. Ниже 1/4 удалось опуститься только с помощью входа 3k−4 (Thm 3.3).

### Чего не хватило в карте: конкретные предложения записей

**1. `freiman-3k-4-distinct-sets`** (новая техника; areas: additive-combinatorics; goals: structure, upper-bound)
- *name:* 3k−4 для различных слагаемых A+B в ℤ/p (Grynkiewicz 2024/25).
- *statement:* G = ℤ/p, |A| ≥ |B|, |A+B| = |A|+|B|+r, C = −(G∖(A+B)). Thm 1.3: если |A+B| ≤ min(|A|+1.0527|B|−3, p−9(r+3)), то P_A, P_B, P_C с общей разностью и |P_X| ≤ |X|+r+1. Thm 1.4: то же при min(|A|+1.01|B|−3, p−r−3). Thm 3.3: при a ∈ (0, 0.212], λ ∈ [0.731, 1], λ|A| ≤ |B| ≤ |A| ≤ min(c₁(a), c_λ(a))p (явные рациональные функции) условие |A+B| ≤ |A|+(1+a)|B|−3 даёт тот же вывод. Conj. 1.2: константа 2, плотность p−r−3−δ_C.
- *barriers:* (i) при плотности 1/5 и |A| ≈ |B| лучшее значение a = 0.1185, против 0.19 у CGG для A = A; (ii) при |B| < 0.731|A| остаётся только 0.0527, так что границы, зависящие от отношения размеров, стремятся к тривиальным при |B|/|A| → 0; (iii) нет непрерывного аналога на 𝕋 при плотности > 10⁻¹⁵⁴⁹ (Candela–de Roton Thm 1.5) или явной плотности (Jing–Meng).
- *example:* LD*(3,1): μ ≤ 0.24449, o_A + o_B ≥ 0.2237 (этот файл).

**2. `zero-twist-pair-covering`** (или пример в `twisted-difference-covering`; goals: upper-bound)
- *name:* финишная лемма для пар с запрещённым значением 0 (Lemma P).
- *statement:* если 0 ∉ (A+B)−2A, (A+B)−2B, (B+B)−2A в ℤ/p, A и B лежат в АП с общей разностью, избыток r ≤ (min k − 5)/2, то K ⊂ A+B, P_{2A} ⊂ A+A, P_{2B} ⊂ B+B попарно не пересекаются, откуда 3(|A|+|B|) ≤ p+3. Применение: твист живёт в конечной компоненте (ℤ/3), а в торовой координате запрещено значение 0, которое аффинная нормализация не сдвигает.
- *barriers:* nested half-shift case (I_B ⊂ I_A, B ≈ A + p/2) при r ∈ [k/2, k]: при плотности 1/5 все неравенства в нём выполняются на границе одновременно; условие 2·A ∩ 2·B = ∅ после нормализации в ℤ/p теряет удвоение.

**3. Барьер в `lossless-character-pullback`:** «Для пар (и вообще наборов множеств) спуск по D без потерь только когда ½-периодичны **все** множества. При спуске одного A множество B заменяется на D(B) с мерой 2β − o_B, и паттерн (B,A,B) теряется. Поэтому примитивная редукция даёт только "хотя бы одно из множеств не ½-периодично"».

**4. Пример в `continuous-3k-4`:** Jing–Meng Thm 1.1 сформулирована для A ≠ B (τ⁻¹µ(A) ≤ µ(B) ≤ µ(A) ≤ η_τ, µ(A+B) < µ(A)+2µ(B)); вывод только в слабой форме, η_τ неявная.

**5. Обновление кейса `erdos-436-model-question-and-barriers`:** строка Path: «LD*(3,1) (fibre-varying): 1/4 → 0.24449 для сбалансированных пар (Grynkiewicz Thm 3.3 + Lemma P); при константе 1/2 в парной гипотезе 3k−4 получается 2/9 и o ≥ 3/10. Полное исключение требует Conj 1.2 и разбора nested case».

## Sources

- D. J. Grynkiewicz, *The 3k−4 theorem modulo a prime: high density for A+B*, [arXiv:2402.15028](https://arxiv.org/abs/2402.15028) (Mathematika 71(3), 2025). Thms 1.1, 1.3, 1.4, 3.3, Cor. 3.4, Conj. 1.2 (v1 text and LaTeX source).
- P. Candela, A. de Roton, *On sets with small sumset in the circle*, [arXiv:1709.04501](https://arxiv.org/abs/1709.04501). Thm 1.5.
- Y. Jing, Y. Meng, *Geometric lifting and Freiman's 3k−4 theorem in compact connected abelian groups*, [arXiv:2609.27322](https://arxiv.org/abs/2609.27322). Thm 1.1.
- P. Candela, D. González-Sánchez, D. J. Grynkiewicz, [arXiv:1909.07967](https://arxiv.org/abs/1909.07967) (A = B only).
- In-house: `non_ld.md` (Props. 5.3, 5.4), `freiman_circle.md` (Lemmas 3.1, 4.1, Thms 4.2, 4.4), `problem_b.md` (Lemma 1, Theorem B), `conjecture_b_prime.md` (§1, Prop. 2.4).
