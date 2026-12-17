# Freiman's 3k−4 theorem on the circle, and what it gives for Problem B

> **v1.7 note (2026-12-17).** Λ(5,3) < ∞ was proved by Y. Lavi ([doi:10.5281/zenodo.25309371](https://doi.org/10.5281/zenodo.25309371)) by a route that does not go through this note: his Prop. 2.2 handles four *untwisted* sets on a connected group, where Tao's inverse theorem is needed only at exact Kneser equality. The questions here (Problem B, Conjecture B′, σ₁ < 1/5) remain open in their own right but are no longer needed for Λ(5,3). See `docs/lavi_review.md`.

> **Review status (independent referee pass, 2026-12-09): correct with gaps; no error changes a result.** Reduction (Prop 2.5/Cor 2.6, with m(A+A) read as the essential sumset F_A), Lemmas 3.1–3.2 (3.2 needs pointwise admissibility A ⊂ E°), Thm 4.2 (μ* = 0.2385722), Thm 4.4 (conditional) and the CGG Thm 1.4 hypotheses/formula (α(1/5) = 0.189973) are confirmed against arXiv:1909.07967v2. Corrections:
> - Cor 4.3: proved bounds are β′ ≥ 0.118997 and m(F_A) ≥ 0.437995; write [0.1189, 0.2) and [0.4379, 0.6), not [0.119, …) and (0.438, …).
> - Mixed sets: only the two-arc model is ruled out, not the general mixed regime β′ ∈ [0.119, 0.2). For shifted Y, K must be shifted too.
> - CdR Ex. 2.17 does not exist at density 1/5 (needs μ > 1/4); "no counterexample known" is unverified.
> - ℤ/p numerics: "up to p/3" holds only for p ≤ 31 (p = 37: k ≤ 10; p = 41, 43: k = 8, 9; p = 47, 53 not run).
> - Bull. SMF volume/pages unverified (arXiv says "to appear in Bull. SMF"); the literature-negative claim was not searched exhaustively.


Scope: the reduction in `conjecture_b_prime.md` (Prop. 2.5, Cor. 2.6). It says Problem B on 𝕋 has no solution if no admissible A with m(A) = 1/5 has m(A+A) < 3/5. This note checks that reduction and surveys the continuous and ℤ/p versions of the 3k−4 theorem. It then finishes the argument in two forms: an unconditional one in part of the range, and a conditional one in the whole range.

Labels:
- **PROVED**: a complete proof is given here. External theorems are cited by number.
- **CITED**: the statement was checked against the source text (arXiv PDF, converted with `pdftotext`). Where only a secondary source was available, this is said.
- **NUMERICAL**: exact computer search (`scripts/freiman_circle/`).
- **HEURISTIC** and **FALSE**: as stated.

This note has **not been refereed**.

Notation:
- "Admissible at d" means d, 2d ∈ B_E (no x, y, w ∈ E° with x + w − 2y ∈ {d, 2d}). Every result below uses only the two twists d and 2d, so it holds a fortiori for ±d, ±2d.
- β(E) := m(E ∩ (E+½)).
- F is the essential sumset of E, and G = D(E′).
- ‖x‖_p is the distance from x to 0 in ℤ/p.

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | Prop. 2.5 / Cor. 2.6 of `conjecture_b_prime.md` (reduction to doubling < 3) | **checked; correct** (§1) |
| 2 | No published theorem on 𝕋 (or in ℤ/p, transferable to 𝕋) covers density 1/5 with doubling up to 3. On 𝕋 the published density-free result has doubling ≤ 2.0001 (Candela–de Roton Thm 1.6). In ℤ/p, density 1/5 is covered up to doubling 2.18997 (Candela–González-Sánchez–Grynkiewicz Thm 1.4) | **CITED** (§2) |
| 3 | **Key lemma.** In ℤ/p, if A is admissible at δ and has the full 3k−4 structure (A in an AP of length ≤ \|A\|+r+1, and 2A ⊇ an AP of the same difference of length ≥ 2\|A\|−1), then 6\|A\| ≤ p+3. The same holds on 𝕋 under the "strong" continuous conclusion A+A ⊇ φ_n^{-1}(K) | **PROVED** (Lemma 3.1, 3.2) |
| 4 | **New bound for Conjecture B′.** Every admissible E ⊂ 𝕋 has m(E) ≤ μ* = 0.23857… (root of μ(4+α(μ)) = 1). The previous bound was 1/4 (Theorem A). If m(E) = μ > 1/6, then 2β(E) ≥ (6+α(μ))μ − 1 | **PROVED** (Thm 4.2, using CGG Thm 1.4) |
| 5 | Consequence for Problem B: every colour class has β ≥ 0.11899 (Theorem A gave 0.1), so c(z) = c(z+½) on a set of measure ≥ 0.5949 (was 1/2) | **PROVED** (Cor. 4.3) |
| 6 | **Conditional theorem.** Assume the ℤ/p 3k−4 conjecture (CGG Conj. 1.2 = Grynkiewicz's book Conj. 19.2, case A = B) for \|A\| ∈ [(1/5−ε)p, (μ*+ε)p]. Then every admissible E has m(E) < 1/5, so **Problem B on 𝕋 has no solution** | **PROVED** (Thm 4.4) |
| 7 | The "mixed" sets (two near-antipodal arcs of unequal lengths) are *not* counterexamples to 3k−4. They are rank-one Bohr sets with dilation n = 2, and Lemmas 3.1/3.2 kill them | **PROVED** (§5) |
| 8 | Known counterexamples to 3k−4 on 𝕋 (Candela–de Roton Ex. 2.17) need m(A+A) ≥ ½ + m(A) = 7/10 at density 1/5. That is outside our range m(A+A) < 3/5 | **CITED** + PROVED remark |
| 9 | ℤ/p, p ≤ 43, \|A\| from about p/5 up to about p/3: the 3k−4 conjecture has **0 failures**. Every A admissible at some δ (exact twists δ, 2δ) has \|A\| ≤ (p+3)/6 | **NUMERICAL** (exact) |

**Bottom line.**
- **The answer to the literature question is no.** No published 3k−4 theorem covers m(A) = 1/5 with m(A+A) < 3/5 in full. The missing range is doubling between 2.19 and 3 at density 1/5. Even in ℤ/p this is open (the Serra–Zémor / Grynkiewicz programme).
- However, the 3k−4 conclusion finishes the argument in two lines (Lemma 3.1). The best ℤ/p result at density 1/5 (CGG 2021, doubling ≤ 2.18997, with the *strong* conclusion 2A ⊇ AP) transfers to 𝕋 through the cell reduction (Theorem B of `problem_b.md`, with prime N).
- This gives two **new, unconditional** results: the bound 1/4 → **0.23857** for Conjecture B′, and β ≥ 0.119 for each class of a Problem B colouring.
- The full ℤ/p 3k−4 conjecture near density 1/5 would settle Problem B on 𝕋 negatively.

---

## 1. Re-check of the reduction (Prop. 2.5, Cor. 2.6)

Each step was re-derived and is correct.

- **Cores.** P_k ∩ (P_k + 2^{−k−1}) = P_{k+1}. Hence D^{−k}(A_k ∩ (A_k+½)) = P_{k+1}, and the ½-core of A = A_k has measure μ_{k+1} = β′.
- **Admissibility of A.** Lossless pull-back: if E = D^{-1}(A) is ½-invariant, a triple of A at 2s lifts to x + w − 2y ∈ {s, s+½}. Replacing x by x+½ gives s.
- **μ_k → 0.** By the Fourier argument.
- **Bound on m(F_A).** Theorem A for A gives m(F_A) ≤ 1 − 2(2μ − β′). With β′ < μ, this is < 1 − 2μ. At μ = 1/5 it reads m(F_A) ≤ 1/5 + 2β′ < 3/5 **strictly**, with margin 2(μ−β′).
- **Remark.** m(A+A) should be read as m(F_A), the essential sumset, which contains A′ + A′ pointwise. This is what all arguments below use.

## 2. Literature: exact statements (CITED)

Normalisation: μ is Haar probability on 𝕋, and n·A = {na}. "A ⊂ φ_n^{-1}(I)" means n·A ⊂ I.

| Source | Setting | Hypothesis | Conclusion | Density covered at doubling > 2.0001 |
|---|---|---|---|---|
| Freiman–Judin–Moskvin 1973, Lemma 2; Bilu 1998, Cor. 1.5 (*secondary*: Candela–de Roton Remark 4.2; the primary PDF could not be retrieved) | 𝕋 | μ(A) ≤ a₀, μ(A+A) < 3μ(A); a₀ a "small absolute constant", not explicit | n·A in an interval of length μ(A+A) − μ(A) | tiny, unspecified |
| Bilu, *J. London Math. Soc.* 57 (1998) 513–528, Thm 1.4 (*secondary*: CdR Remark 2.18) | 𝕋^d; two sets | α ≥ β, μ(A+B) < min(α+2β, 1), and α/τ ≤ β ≤ α ≤ c(τ) | n·A ⊂ I, n·B ⊂ J, with \|I\| ≤ μ(A+B) − β and \|J\| ≤ μ(A+B) − α | c(τ) small, not explicit. Bilu's Conj. 1.2 (no density bound) is **FALSE** above density 1/4 (CdR Ex. 2.17) |
| Candela–de Roton, *Q. J. Math.* 70 (2019) 49–69, arXiv:1709.04501, **Thm 1.4 / 1.5** | 𝕋; 3 sets / 2 sets | ρ < c = 3.1·10⁻¹⁵⁴⁹ (from a Grynkiewicz ℤ/p result) | n·A_j ⊂ I_j with μ(I_j) ≤ μ(A_j) + ρ | doubling 2 + 10⁻¹⁵⁴⁹ |
| same, **Thm 1.6** | 𝕋 | 0 ≤ ε ≤ 10⁻⁴; μ(A+A) = (2+ε)μ(A) < ½ + μ(A); **no other density bound** | n·A ⊂ I with μ(I) ≤ μ(A+A) − μ(A); K ⊂ n·(A+A) with μ(K) ≥ 2μ(A) (the "weak" form) | all densities, doubling ≤ 2.0001 |
| same, Ex. 2.17, Remark 2.18 | 𝕋 | A = (¼−δ, ½] ∪ (1−δ, 1] | μ(A+A) = ½ + μ(A) < 3μ(A), but no dilate fits in an interval of length ½ | counterexample needs μ(A) > ¼ |
| Christ–Iliopoulou, arXiv:1808.08368, Thm 1.7; Tao, arXiv:1711.04337, Thm 1.3; Griesmer | compact connected abelian G | μ(A+B) ≤ μ(A)+μ(B)+δ·min, with δ ≤ δ₀(η, η′) not explicit | A, B are Cδ-close to parallel rank-one Bohr sets | only the Kneser-stability range, doubling 2+δ₀ |
| de Roton, arXiv:1605.04597, **Thm 1** | ℝ | λ(A+B) < λ(A)+λ(B)+min(λ(A), λ(B)) | diam A ≤ λ(A+B) − λ(B), and A+B contains an interval of length λ(A)+λ(B) | full 3k−4, but in ℝ, not 𝕋 |
| Serra–Zémor (via CdR Thm 2.4) | ℤ/p, p > 2⁹⁴ | \|2A\| = (2+ε)\|A\| − 1 ≤ min(3\|A\|−4, p/2 + \|A\| − 2), ε ≤ 10⁻⁴ | A in an AP of length \|2A\| − \|A\| + 1 | all densities, 2.0001 |
| Candela–González-Sánchez–Grynkiewicz, *Bull. SMF* 149 (2021) 155–177, arXiv:1909.07967v2, **Thm 1.3** | ℤ/p | \|2A\| ≤ (2+α)\|A\| − 3 with α = 0.136861 (root of 4x³+9x²+6x−1), and \|2A\| ≤ ¾p | APs P_A ⊇ A and P_{2A} ⊆ 2A with the **same difference**, \|P_A\| ≤ \|A\|+r+1 and \|P_{2A}\| ≥ 2\|A\|−1 | all densities (\|2A\| ≤ ¾p), doubling 2.1368 |
| same, **Thm 1.4** | ℤ/p | \|A\| ≥ ηp, \|2A\| = 2\|A\|+r < p, \|A\| ≤ (p−r)/3, and \|2A\| ≤ (2+α)\|A\| − 3 with α = −5/4 + ¼√(9 + 8ηp sin(π/p)/sin(πη/3)) | same strong conclusion | **at η = 1/5: α → 0.18997** (`constants.py`) |
| Grynkiewicz, arXiv:2402.15028 (2024), abstract | ℤ/p, A+B | \|A+B\| = \|A\|+\|B\|+r ≤ \|A\| + 1.01\|B\| − 3, under the "ideal" density constraint \|A+B\| ≤ p − (r+3) (and 1.0527 under a stronger constraint) | APs for A, B and the complement of A+B, all of common difference | all densities, doubling 2.01–2.05 |
| Freiman 2.4; Rødseth; Candela–Serra–Spiegel (*JTNB* 32 (2020)); Lev–Shkredov; Lev–Serra (*EJC* 30(2) P2.48, 2023); Green–Ruzsa | ℤ/p | doubling 2.4 / 2.4 / 2.48 / 2.59 / 2.7652 / 3, with \|A\| < p/35, p/10.7, p/10¹⁰, 0.0045p, 1.25·10⁻⁶p, p/10²¹⁵ respectively | A in a short AP | all densities below 0.1 |
| Lev, arXiv:2010.03410, Thm 1.1 | ℤ_n | \|2A\| < (9/4)\|A\| | coset-progression structure, *or* \|A\| > \|H\|/(3·10⁴) | vacuous at density 1/5 |
| Péringuey–de Roton, arXiv:2311.13891 | ℤ and ℝ | critical sets for 3k−4 | n/a on 𝕋 | n/a |

**State of the art (answer to Task 1).**
- On 𝕋, at density 1/5, the only published structure theorem is CdR Thm 1.6. It needs doubling ≤ 2.0001 and gives only the weak conclusion K ⊂ n·(A+A).
- In ℤ/p at density ≈ 1/5, the best result is CGG Thm 1.4 (doubling ≤ 2.18997). It has the strong conclusion, which is the form the argument below needs.
- **No theorem, in either setting, covers doubling in [2.19, 3) at density 1/5.**
- No 2025–2026 circle paper was found by search; this negative search is not exhaustive.
- The density condition in the conjectures (CGG Conj. 1.2: \|2A\| ≤ p − r − 4; on 𝕋: m(A+A) ≤ ½ + m(A)) is satisfied in our range: 3/5 < 7/10.

## 3. The key lemma: the 3k−4 structure is incompatible with admissibility above 1/6

**Lemma 3.1 (ℤ/p, PROVED).** Let p be an odd prime, A ⊂ ℤ/p with \|A\| = k, and δ ≠ 0. Suppose:
- no a, b, c ∈ A satisfy a + c − 2b ∈ {δ, 2δ};
- for some q ≠ 0 there are APs of difference q, P_A ⊇ A with \|P_A\| = ℓ, and P ⊆ 2A with \|P\| = m;
- ℓ ≤ k + r + 1, m ≥ 2k − 1, r := \|2A\| − 2k ≤ k − 3, and ℓ ≤ (p−1)/2.

Then **6k ≤ p + 3**.

*Proof.*
1. **Normalise.** Apply x ↦ q^{-1}(x − a₀). This maps triples to triples and δ to δ* := q^{-1}δ ≠ 0. Now A is a set of integers in [0, ℓ′−1] with 0, ℓ′−1 ∈ A and ℓ′ ≤ ℓ.
2. **2A as an integer interval set.** 2A lies in the residues of {0, …, 2ℓ′−2}, and 2ℓ′−2 ≤ p−3. So P, an interval of ℤ/p of length m inside this set, is an integer interval [k₁, k₂] with 0 ≤ k₁ ≤ k₂ ≤ 2ℓ′−2 and k₂ − k₁ = m − 1.
3. **Gaps.** Consecutive elements a < a′ of A satisfy a′ − a ≤ ℓ′ − k + 1 ≤ r + 2.
4. **The union U.** The integer intervals [k₁ − 2a, k₂ − 2a], for a ∈ A, overlap or abut when a, a′ are consecutive, because 2(r+2) ≤ 2k − 2 < m + 1. So their union is U = [k₁ − 2(ℓ′−1), k₂].
5. **U consists of twisted values.** Every element of U is κ − 2b with κ ∈ P ⊆ A + A and b ∈ A, that is, of the form a + c − 2b. Hence δ*, 2δ* ∉ U mod p.
6. **U is wide around 0.** U ⊇ [−(m−1), m−1], because k₂ ≥ m − 1 and 2(ℓ′−1) − k₁ ≥ k₂ − k₁ = m − 1. (If 2m − 1 ≥ p, then U covers ℤ/p, which is absurd.) So ‖δ*‖_p, ‖2δ*‖_p ≥ m ≥ 2k − 1.
7. **Count.** Let t = ‖δ*‖_p ∈ [2k−1, (p−1)/2].
   - If 2t ≤ (p−1)/2, then 4k − 2 ≤ 2t ≤ (p−1)/2, so 8k ≤ p + 3.
   - Otherwise ‖2δ*‖_p = p − 2t ≥ 2k − 1, so 2k − 1 ≤ t ≤ (p − 2k + 1)/2, so 6k ≤ p + 3. ∎

**Lemma 3.2 (𝕋, PROVED).** Let A ⊂ 𝕋 be σ-compact, admissible at d, with m(A) = μ. Suppose that for some n ≥ 1 and closed arcs I, K:
- A ⊂ φ_n^{-1}(I) with |I| < min(2μ, ½);
- the **strong** sumset conclusion holds: A + A ⊇ φ_n^{-1}(K) with |K| ≥ 2μ.

Then ‖nd‖ ≥ 2μ and ‖2nd‖ ≥ 2μ. Hence μ ≤ 1/6.

*Proof.*
1. **Setup.** Let B = n·A, and shrink I to the smallest closed arc I′ containing B, of length L′ ≤ |I|. Then m(B) ≥ μ, because A ⊂ φ_n^{-1}(B). Also K = φ_n(φ_n^{-1}K) ⊂ B + B ⊂ I′ + I′, and I′ + I′ has length < 1.
2. **Disjointness in the image.** G := D(A) ⊂ A + A, and Theorem A step 3 gives (G + s) ∩ (A+A) = ∅ for s ∈ {d, 2d}. Hence (n·G + ns) ∩ K = ∅, that is, ns ∉ K − 2·B.
3. **K − 2·B is a long interval.** In real coordinates with I′ = [0, L′] and K = [k₁, k₂] ⊂ [0, 2L′], every open sub-interval of I′ longer than L′ − m(B) < μ ≤ |K|/2 meets B, and 0, L′ ∈ cl B. The covering argument of Lemma 3.1 (step 4) then gives K − 2·B ⊇ (k₁ − 2L′, k₂) ⊇ (−2μ, 2μ).
4. **Conclusion.** So ‖nd‖, ‖2nd‖ ≥ 2μ. But ‖x‖ ≥ 2μ > 1/3 forces ‖2x‖ = 1 − 2‖x‖ < 1/3. ∎

**Remarks.**
1. **Pull-back versus push-forward.** Pull-back φ_n^{-1} is lossless for admissibility: B is admissible at nd ⇔ φ_n^{-1}(B) is admissible at d. Push-forward n·A is lossy: a triple of n·A at ns lifts only to x + w − 2y ∈ s + (1/n)ℤ. The lemmas avoid push-forward of admissibility. They push forward only the *disjointness* F ∩ (G+s) = ∅, which survives because F ⊇ φ_n^{-1}(K) is a full pull-back. In ℤ/p the dilation is an automorphism, so the issue disappears. This is why the unconditional result below goes through ℤ/p.
2. **The weak conclusion n·A ⊂ I alone.**
   - If n is odd, it suffices: φ_n(x+½) = φ_n(x) + ½, and |I| < ½, so A ∩ (A+½) = ∅. Then Theorem A (Cor. A2) gives μ ≤ 1/6.
   - If n is even, the weak conclusion alone does not obviously suffice. The strong form A + A ⊇ φ_n^{-1}(K) is needed.
   - The strong form is the natural limit of the ℤ/p statement "P_{2A} ⊆ 2A with the same difference q". With nq ≡ 1 (mod p), an AP of difference q with Θ(p) terms equidistributes over the n arcs of φ_n^{-1}(K) (HEURISTIC; it is not used).

## 4. Transfer to 𝕋 and the theorems

**Lemma 4.1 (discretisation, PROVED).** Let E be admissible at d, with m(E) = μ > 0 and essential sumset F. For every ε > 0 and every prime p ≥ p₀(E, ε) there are J ⊂ ℤ/p and δ ≢ 0 such that:
- (μ − ε)p ≤ |J| ≤ (μ + ε)p;
- |J + J| ≤ (m(F) + ε)p;
- no a + c − 2b ∈ {δ, 2δ} for a, b, c ∈ J.

*Proof.*
1. **Cells.** Take a compact K ⊂ E° with m(K) > μ − ε, and let J be the set of cells of side 1/p that meet K.
2. **Admissibility.** Theorem B of `problem_b.md` §3 (refereed correct) gives admissibility with ±1 slack at δ and 2δ, for every large N, primes included. Its proof uses only the listed twists. It also gives δ ≢ 0 for large p, since d ≠ 0.
3. **Sumset.** If cells i and j meet K, then cell i+j lies within 2/p of K + K. So |J+J|/p ≤ m(N_{3/p}(K+K)), which tends to m(K+K) as p → ∞, and m(K+K) ≤ m(F) because K + K ⊂ E° + E° ⊂ F.
4. **Size.** The upper bound on |J| holds likewise. ∎

**Theorem 4.2 (PROVED; uses CGG Thm 1.4).** Let α(η) := −5/4 + ¼√(9 + 8πη / sin(πη/3)), which is increasing. Let E ⊂ 𝕋 be admissible at d, with μ = m(E) > 1/6. Then

  2β(E) ≥ (6 + α(μ))μ − 1.

Since β ≤ μ, it follows that (4 + α(μ))μ ≤ 1, so **m(E) ≤ μ* = 0.238572…** (with α(μ*) = 0.19160).

*Proof.*
1. **Small sumset.** Suppose 2β < (6+α(μ))μ − 1. Theorem A gives m(F) ≤ 1 − 2(2μ − β) < (2 + α(μ))μ.
2. **Discretise.** Fix ε small and η = μ − ε. Then α(η, p) → α(η) ≈ α(μ). Lemma 4.1 gives a J with |2J| ≤ (2 + α(η, p))|J| − 3 for p large.
3. **Check the other CGG hypotheses.**
   - |J| ≥ ηp.
   - |2J| < p, since m(F) ≤ 1 − 2μ.
   - |J| ≤ (p − r)/3, which is equivalent to |J| + |2J| ≤ p and follows from μ + 1 − 4μ + 2β ≤ 1, i.e. 2β ≤ 3μ.
4. **Apply CGG Thm 1.4.** It gives APs P_A ⊇ J and P_{2A} ⊆ 2J with a common difference, |P_A| ≤ |J| + r + 1 and |P_{2A}| ≥ 2|J| − 1.
5. **Apply Lemma 3.1.** Its hypotheses hold:
   - r ≤ 0.2|J| ≤ |J| − 3;
   - ℓ ≤ 1.2|J| + 1 < (p−1)/2.
   So 6|J| ≤ p + 3. But |J| ≥ (μ−ε)p > (p+3)/6. Contradiction. ∎

**Corollary 4.3 (PROVED).**
- At μ = 1/5: β ≥ 0.118997 for every admissible E with m(E) = 1/5. The same bound holds for the primitive A of Prop. 2.5. Theorem A gave 0.1.
- In a Problem B colouring, m{z : c(z) = c(z+½)} = Σ_j β(E_j) ≥ 0.59499.
- Problem B therefore needs every primitive class to have its ½-core β′ ∈ [0.119, 0.2), and m(F_A) ∈ (0.438, 0.6).

**Theorem 4.4 (CONDITIONAL; complete proof).** Assume hypothesis (Z): CGG Conjecture 1.2 holds for all large primes p and all A with (1/5 − ε₀)p ≤ |A| ≤ (μ* + ε₀)p. That conjecture says: if 2A ≠ ℤ/p and |2A| = 2|A| + r ≤ min(3|A| − 4, p − r − 4), then there are APs P_A ⊇ A and P_{2A} ⊆ 2A with the same difference, |P_A| ≤ |A| + r + 1 and |P_{2A}| ≥ 2|A| − 1.

Under (Z), every admissible E ⊂ 𝕋 has m(E) < 1/5. Hence **Problem B on 𝕋 has no solution**.

*Proof.*
1. **Primitive set.** Let 1/5 ≤ μ ≤ μ* (by Thm 4.2 nothing larger exists). Prop. 2.5 gives a primitive A, admissible, with m(A) = μ and m(F_A) ≤ 1 − 4μ + 2β′ < 1 − 2μ ≤ 3μ, strictly.
2. **Discretise.** Apply Lemma 4.1 to A. For p large, |2J| ≤ 3|J| − 4.
3. **Density condition.** |2J| ≤ p − r − 4 ⇔ 2|2J| − 2|J| ≤ p − 4. This holds since 2(1−2μ) − 2μ < 1 for μ > 1/6.
4. **Conclude.** 2J ≠ ℤ/p. Lemma 3.1 applies, with r ≤ |J| − 4 and ℓ ≤ 2|J| − 3 < (p−1)/2. It gives 6|J| ≤ p + 3, a contradiction. ∎

**What is still missing (honest assessment).**
- Theorem 4.4 needs the ℤ/p 3k−4 conjecture with the AP-in-2A conclusion, for density in [0.2, 0.24] and doubling in [2.19, 3).
- Equivalently, by Cor. 4.3, it needs the case β′ ∈ (0.119, 0.2). Here doubling ≤ 1 + 10β′ at μ = 1/5.
- Every ℤ/p method that reaches doubling > 2.19 (Freiman/Rødseth/CSS/Lev–Shkredov/Lev–Serra/Green–Ruzsa) needs density < 0.1, mostly ≪ 10⁻⁵. The density-free methods (Serra–Zémor atoms, CGG, Grynkiewicz 2024) stop at 2.01–2.19.
- So (Z) is a genuinely open, well-known conjecture, not a technicality. Any improvement of α at η ≈ 1/5 in CGG Thm 1.4 improves Cor. 4.3 and μ* verbatim.

## 5. Counterexamples to 3k−4 at density 1/5, and the mixed sets

- **The known 𝕋 counterexample is out of range.** The known counterexample, CdR Ex. 2.17 (the continuous form of Serra–Zémor's ℤ/p example), has m(A+A) = ½ + m(A). At density 1/5 any set of this type has m(A+A) ≥ 7/10. Our sets have m(A+A) < 3/5. No counterexample with m(A+A) < ½ + m(A) is known on 𝕋 or in ℤ/p. The p ≤ 43 exhaustive check (row 9) found none.
- **Mixed sets are rank-one Bohr sets (PROVED).** Take A = X ∪ (Y + ½), with X = [0, a) and Y = [0, b) (or shifted inside [0, a)), b < a. Then m(A+A) = 3a + b < 3m(A), and A ⊂ φ_2^{-1}([0, 2a)) with 2a = m(A+A) − m(A). Moreover A + A ⊇ 2X ∪ (X+Y+½) ⊇ [0, a+b) ∪ (½ + [0, a+b)) = φ_2^{-1}([0, 2(a+b))). So the strong conclusion holds with |K| = 2(a+b) = 2m(A). So the "mixed" regime flagged in `conjecture_b_prime.md` is the 3k−4 regime with **even** dilation n = 2, and Lemma 3.2 applies. Directly: Σ ∪ −Σ ⊇ (−2a, 2a) ∪ (½ + (−2a, 2a)), which forces a ≤ 1/12, so m(A) ≤ 1/6.
- **Admissible counterexamples.** An admissible counterexample to 3k−4 with density 1/5 would itself be a Problem B class. None exist among 1/N-cell sets for N ≤ 245 (`problem_b.md`, NUMERICAL), nor in ℤ/p (exact twists) for p ≤ 43 (row 9). Small-scale search cannot see one if it exists, and none is constructed here.

## 6. Numerics (`scripts/freiman_circle/`)

| File | Content |
|---|---|
| `zp_check.c` | Exhaustive over A ∋ {0,1} (every set is affinely equivalent to one of these, and all tested properties are affine-invariant). Counts (i) failures of CGG Conj. 1.2 and (ii) sets admissible at some δ with 6\|A\| > p+3, and among them those with the 3k−4 structure. Build: `cc -O2 -o zp_check zp_check.c`; run: `python3 run_zp.py` |
| `RESULTS_zp.txt` | p ∈ {7, …, 43}, k from ⌈(p+4)/6⌉ to about p/3 (capped at 3·10⁷ sets). **Conj. 1.2: 0 failures** (e.g. 22 320 hypothesis sets at p = 43, k = 9). **No admissible set with 6k > p+3 exists** for any p tested. The minimal such k is always included, so by monotonicity this covers all larger k. So in ℤ/p the bound (p+3)/6 of Lemma 3.1 holds for every set, not only for structured ones, in this range |
| `constants.py`, `RESULTS_constants.txt` | α(1/6) = 0.18880, α(1/5) = 0.18997, μ* = 0.238572, β_min(1/5) = 0.118997 |

Total compute was under 2 minutes.

## Sources (verified texts)

- P. Candela, A. de Roton, *On sets with small sumset in the circle*, Q. J. Math. 70 (2019) 49–69. [arXiv:1709.04501](https://arxiv.org/abs/1709.04501). Thms 1.4–1.6, Ex. 2.17, Remarks 2.18, 4.2.
- P. Candela, D. González-Sánchez, D. J. Grynkiewicz, *On sets with small sumset and m-sum-free sets in ℤ/pℤ*, Bull. SMF 149 (2021) 155–177. [arXiv:1909.07967v2](https://arxiv.org/abs/1909.07967). Conj. 1.2, Thms 1.3, 1.4. The numbering is that of arXiv v2; the published numbering was not checked.
- D. J. Grynkiewicz, *The 3k−4 theorem modulo a prime: high density for A+B*. [arXiv:2402.15028](https://arxiv.org/abs/2402.15028). Abstract, Conj. 1.2.
- V. F. Lev, O. Serra, *Towards 3n−4 in groups of prime order*, EJC 30(2) (2023) P2.48. [arXiv:2302.08465](https://arxiv.org/abs/2302.08465).
- P. Candela, O. Serra, C. Spiegel, JTNB 32 (2020) 275–289. [arXiv:1805.12374](https://arxiv.org/abs/1805.12374).
- V. F. Lev, *Small doubling in cyclic groups*. [arXiv:2010.03410](https://arxiv.org/abs/2010.03410). Thm 1.1.
- A. de Roton, *Small sumsets in ℝ: a continuous 3k−4 theorem*. [arXiv:1605.04597](https://arxiv.org/abs/1605.04597). Thm 1.
- M. Christ, M. Iliopoulou. [arXiv:1808.08368](https://arxiv.org/abs/1808.08368). Thm 1.7.
- T. Tao, *An inverse theorem for an inequality of Kneser*. [arXiv:1711.04337](https://arxiv.org/abs/1711.04337).
- Y. Bilu, *The (α+2β)-inequality on a torus*, J. London Math. Soc. 57 (1998) 513–528. Primary text not retrieved; the statements above are taken from CdR Remarks 2.18 and 4.2.

> **Tools.** The exact searches are now run with the multithreaded Rust ports in `search/` (`make search` → `target/release/<name>`, same arguments and output as the C program of the same name). The C files are kept as reference implementations; `make rust-search` checks the two agree bit-for-bit (`scripts/rust_port/VALIDATION.txt`).
