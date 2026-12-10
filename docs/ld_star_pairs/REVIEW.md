# Referee report: LD*(3,1) pairs, three routes

Referee pass of 2026-12-10, independent of the authors. Scope: `route_3k4.md`, `route_structure.md`, `route_numerics.md` and their scripts, checked against `non_ld.md` §5, `freiman_circle.md` and `problem_b.md`.

**Sources re-read by the referee:**
- arXiv:2402.15028v1 (Grynkiewicz): `pdftotext` of the PDF, plus the LaTeX source (`main.tex`, lines 754–760 for Thm 3.3).
- arXiv:1711.04337 (Tao): `pdftotext`, §1.

**Independent computations** (referee scripts, not in the repo; written from scratch, not reusing the authors' encodings):
- sympy/numpy for the constants;
- python-sat (Minisat22) for the cell models;
- every run used `nice -n 10` with at most 4 processes, and none were left running.

Verdict scale: **correct**, **correct with gap** (gap named), **wrong** (counterexample given).

---

## 1. `route_3k4.md`

| # | Claim (label in note) | Verdict | Notes |
|---|---|---|---|
| 1 | Literature table §2: Thm 1.1, Conj 1.2, Thm 1.3, Thm 1.4, Thm 3.3, Cor 3.4 of 2402.15028 (CITED) | **correct** | See the details below this table. |
| 1a | Thm 3.3 constants: formulas for c₁, c_λ; a(1/5) = 0.118502 | **correct** | My transcription of the LaTeX agrees symbol for symbol with `route3k4_constants.py`. sympy shows c₁(a) − c_{β=1}(a) ≡ 0. Referee values: a(1/6) = 0.137610, a(1/5) = 0.118502, a(0.22) = 0.106203, a(0.24) = 0.093218, a(1/4) = 0.086451. Cor. 3.4 sanity: c_{0.8}(0.105) = 0.203368 ≥ 1/5, and c_{0.8484}(1/9) = 0.212163, c₁(1/9) = 0.212147 = 1963/9253. |
| 1b | "On 𝕋 nothing usable for A ≠ B at density 1/5" (Candela–de Roton Thm 1.5, Jing–Meng Thm 1.1) | **not re-checked** | I did not re-read 1709.04501 or 2609.27322. Keep this as a literature remark, not a CITED claim, until it is checked. |
| 2 | Lemma P: 3(k_A + k_B) ≤ p + 3 (PROVED) | **correct** | Proof checked line by line; points (a)–(d) are below the table. |
| 2a | Lemma P exhaustive check, p ≤ 31; maxima ⌊(p+3)/3⌋ (NUMERICAL) | **plausible, not re-run** | The arithmetic ⌊(p+3)/3⌋ = 6, 7, 8, 10, 11 for p = 17…31 is right. |
| 3 | Lemma D, discretisation for pairs (PROVED) | **correct** | The argument is Lemma 4.1 of `freiman_circle.md` verbatim. The gap recorded for that note applies here too: "pattern-free" must be the density-point form, and the compact sets must lie in the sets of density points. |
| 4 | Theorem 1: m(A ⊕ B) ≥ α + (1+a)β, so o_A + o_B ≥ 3α + (3+a)β − 1, for α + β > 1/3 (PROVED) | **correct with two small gaps** | Both gaps are below the table. |
| 5 | Corollary 1: μ** = 0.244487, a(μ**) = 0.090205, and the λ table (PROVED) | **correct** | Recomputed independently: μ** = 0.2444865, a = 0.0902053. The λ table agrees to 6 decimals. Monotonicity of μ(4 + a(μ)) is numerical; say so. **Missing consequence:** see the paragraph below the table. |
| 6 | Corollary 2: o_A + o_B ≥ 0.223700 per colour; sum over colours ≥ 1.118502; m(A_j ⊕ B_j) ∈ [0.4237, 0.6] (PROVED) | **correct** | The notation σ_i clashes with σ₁ of `problem_b.md` and `route_numerics.md` (see §4). |
| 7 | Theorem 2, conditional on (Z_½): μ ≤ 2/9 and o_A + o_B ≥ 3/10 (PROVED, conditional) | **correct** | Density: \|A+B\| + r + 4 ≤ (α + 2β)p + O(εp) < p. Lemma P needs r ≤ (½ − η)k_B − 3 ≤ (k_B − 5)/2. Arithmetic: 4.5μ ≤ 1 gives μ ≤ 2/9, and 3/5 + 3.5/5 − 1 = 3/10. The hypothesis is a special case of Conj. 1.2. |
| 8 | §6, full conjecture plus nested case (HEURISTIC) | **labelled correctly** | Not to be stated as a result. |
| 9 | §5 "Further inequalities" (PROVED remarks) | **correct** | |

**Item 1, literature details.** The following match the v1 text:
- Thm 1.3: \|A+B\| ≤ min(\|A\| + 1.0527\|B\| − 3, p − 9(r+3)), A + B ≠ G, \|A\| ≥ \|B\|, no ratio condition; conclusion P_A, P_B, P_C with a common difference and \|P_X\| ≤ \|X\| + r + 1.
- Thm 1.4: 1.01 and p − r − 3.
- Thm 3.3: α ∈ (0, 0.212], β ∈ [0.731, 1], β\|A\| ≤ \|B\| ≤ \|A\| ≤ min(c₁, c_β)p. It has no separate A + B ≠ G hypothesis; its proof derives \|A+B\| ≤ ¾p.
- Conj. 1.2: δ_B and δ_C as quoted.
- The abstract's density phrase "\|A+B\| ≤ \|A\| + \|B\| − 9(r+3)" is a typo in the abstract. The theorem statement reads p − 9(r+3), and the note uses the statement, correctly.
- The note's Thm 1.1 row has "\|P_X\| ≤ \|A\| + r + 1". That typo is Grynkiewicz's own; Lemma P uses only P_{A+B}.

**Item 2, Lemma P, points checked:**
- (a) Step 4: \|A+A\|_ℤ ≤ 3k_A − 4 and \|A+B\|_ℤ ≤ k_A + 2k_B − 4 both follow from min k ≥ 2r + 5. This covers δ = 1 in Thm 1.1. The difference is 1 because gcd(A − A) = 1.
- (b) Step 5: the overlap needs \|K\| ≥ 2r + 4 and \|P_{2B}\| ≥ 2r + 4; both hold, since \|K\| ≥ 4r + 9. The key point is right: U = K − I_A as integer intervals, so "no multiple of p in U" is exactly K ∩ I_A = ∅ mod p.
- (c) Step 6: if an integer interval is longer than p, pass to a sub-interval of the stated length. Condition 4 guarantees the residues are distinct.
- (d) Sharpness, by the arcs [0, p/6) and +p/3: correct up to O(1).

**Item 4, Theorem 1, the two gaps:**
- (i) Relabelling when α = β. The hypothesis of Thm 1.3/3.3 is \|A+B\| ≤ (larger) + (1+a)(smaller) − 3. If \|J_B\| > \|J_A\|, the loss is a(\|J_B\| − \|J_A\|) ≤ 2aεp, which ε ≪ η absorbs. Say this explicitly.
- (ii) Case (ii) at λ = 1 requires λ′ < 1, while Cor. 2 uses a(1/5) = a(1/5, 1). Referee check: min(c₁, c_{λ′}) = c₁ for λ′ ∈ [0.9, 1), and a(1/5, λ′) = 0.1185019 for λ′ = 0.9, 0.99, 0.999, 0.9999. So no continuity argument is needed. State that c_{λ′}(a) ≥ c₁(a) near λ′ = 1 (numerically: c_λ(0.1185) = 0.2084 at λ = 0.91) and the limit is exact.
- The density checks in case (i) are correct: α + β + 10aβ ≤ ½ + 0.132 < 1. So is r ≤ a\|J_B\| − 3 ≤ (\|J_B\| − 5)/2.

**Item 5, missing consequence of Corollary 1.** Since α ≥ β, the inequality 2α + (2+a)β ≤ 1 gives an **effective, ratio-uniform** bound on the smaller set. Maximising over λ (referee script, 400-point grid in λ) gives **sup min(α, β) ≤ 0.244487**, attained at λ = 1. For λ ≤ 0.731 the bound is at most 0.209. This should be stated. It makes Theorem 3 of `route_numerics.md` redundant (see §3). Item 9 of the §0 table ("no uniform bound") is true only for the *mean* (α+β)/2. Reword it.

## 2. `route_structure.md`

| # | Claim | Verdict | Notes |
|---|---|---|---|
| S1 | o_A ≥ 1/10 and o_B ≥ 1/10 separately (PROVED) | **correct** | See below the table. |
| S1′ | Σ_j o_{A_j} ≥ ½ and Σ_j o_{B_j} ≥ ½ | **correct** | |
| S2 | Σ_j m(A_j + B_j) ≤ 1 + q₁ + q₂, with no joint gain (PROVED) | **correct** | The pointwise count is correct, and ∫\|S₁\| = 2 − q₁. |
| S2-strict | q₁ + q₂ > 1, conditional on (Eq) | **correct, and (Eq) is not a hypothesis** | (Eq) is Kneser 1956, Satz 2; Tao 1711.04337 Cor. 1.4 reproves it for compact sets. The proof is fine (m(A_j+B_j) ≥ 2/5 + \|o_A − o_B\| from S1, then the parity of n). How to remove the condition is below the table. |
| S3 | E = A ∩ (B − t) is a Problem B set at {±t, ±2t} (PROVED) | **correct** | All four words were checked: W1 gives −t, W2 gives +t, W3 gives +2t, W4 gives −2t. Thm 4.2 of `freiman_circle.md` holds for every d, and for t ∈ {0, ½} the set E is null. Two slips are listed below the table. |
| S3-cons | κ(t), ∫κ = 1/5, reduction "B′ + (R) ⇒ no LD*(3,1)" | **correct** | |
| S4 | Prop. 5.4 system sharp at 1/4: A = {{10x} ∈ [0,¼)}, B = A + 1/20 (PROVED) | **correct** | See below the table. |
| S4-num | Five balanced colours satisfy the Prop. 5.4 system (NUMERICAL) | **confirmed** | Referee SAT at N = 20: SAT. Single colour: 4/20, 6/30, 10/40, reproduced. |
| S5 | Lossless descent for pairs (PROVED) | **correct** | Same as the pull-back in `route_3k4.md` §1. |
| #6 | Any three classes give 1/6 and 5-colour UNSAT; any two give SAT (NUMERICAL) | **confirmed (spot checks)** | Referee, N = 30 single colour: pairs {12, 13, 14, 23, 24, 34} → 7, 6, 6, 6, 6, 7, and all four triples → 5. Five colours, N = 20: {W1,W2,W4} UNSAT, {W1,W3,W4} UNSAT, {W1,W4} SAT. |
| #7 | Rigidity at the optimum (NUMERICAL) | **confirmed** | Referee enumeration: N = 12, 18, 24 give 6, 8, 14 solutions, all translates (identical counts). |
| #8 | Exact ℤ/p optimum ⌊(p+1)/6⌋ (NUMERICAL) | **confirmed** | p = 11, 13, 17, 19, 23, 29, 31. |
| §7.3 | "Minimal open problem": any three classes give min ≤ 1/6 | **correctly stated as open** | |

**S1, what was checked.**
- The identity A⁰ + B = D⁻¹(D(A⁰) + D(B)) holds; it uses that A⁰ is a full D-preimage.
- m(D(A⁰)) = o_A and m(D(B)) = 2β − o_B.
- Raikov on 𝕋 applies to the essential sumsets: 1_{A⁰} * 1_B(z) > 0 iff 1_{D(A⁰)} * 1_{D(B)}(2z) > 0.
- At α = β = 1/5 the two cases give 1/5 and 1/10. Note that only W1, W2 and the degenerate W3/W4 are used.

**S2, how to remove the condition.** For *measurable* sets and the *essential* sumset, (Eq) follows from Tao Thm 1.5:
- A +_δ B ⊂ A ⊕ B, so for every ε, A is ε-close to φ_{k_ε}⁻¹(I_ε).
- The frequencies k_ε are bounded. Otherwise 1_{φ_k⁻¹I} → α weakly, which contradicts ‖1_A − 1_{φ_k⁻¹I}‖₁ → 0.
- So along a subsequence k is fixed and the arcs converge, which gives exact equality.

Write this out and relabel the strictness **PROVED (CITED: Tao Thm 1.5 / Kneser Satz 2)**.

**S3, two slips:**
- "m(A ∩ (B − t)) = m(A) for t = ±1/3": only t = +1/3 (B − 1/3 = A).
- σ_B is σ₁ in the house notation (see §4).

**S4, what was checked:**
- 2·A = {{5y} ∈ [0,¼)}, 2·B = {{5y} ∈ [½,¾)}, A + B = {{5z} ∈ [¼,½) ∪ [¾,1)}. These are disjoint, with total measure 1. Also B + ½ = B and A ∩ B = ∅.
- The example satisfies **exactly** the hypotheses of Prop. 5.4 (W1, W2, and the degenerate W3/W4 relation A ∩ (B + {0,½}) = ∅).
- The note does **not** present it as a six-pattern solution, and it says W3 fails.
- **Must-fix (minor):** W4 fails too, since B + B = {{10z} ∈ [0,½)} ⊇ 2·A. Say "W3 and W4 both fail".

## 3. `route_numerics.md`

| # | Claim | Verdict | Notes |
|---|---|---|---|
| 1 | Pair problem = four disjointness relations (PROVED) | **correct** | |
| 2 | Prop. 1: (E, E+d) is admissible iff E is Problem B at ±d, ±2d (PROVED) | **correct** | The bracket values were recomputed: 112, 211 → +1; 122, 221 → −1; 121 → −2; 212 → +2. The degenerate x = w case is included as ±2d with a₁ = a₃. The barrier consequence (σ_pair < 1/5 ⇒ σ₁ < 1/5) is correct and important. |
| 3 | Lemma 2: arcs satisfy 3(a + b) ≤ 1 (PROVED) | **wrong as stated; fixable** | Two errors, given below the table. |
| 4 | Theorem 3: sup min(α, β) < 1/4, ineffective, via Tao Thm 1.5 (PROVED) | **correct, but superseded** | See below the table. |
| 5 | Level-2 pseudo-solution up to α = ½ (PROVED) | **correct** | Checked: 2α² ≤ α, and f̂ ± ĝ = α − α² ∓ α² ≥ 0 iff α ≤ ½. This holds in ℤ/N (N odd); it is not a statement about 𝕋. |
| 6, 7 | LP values 1/2 and 1/3; SDP tracks ⌊p/4⌋ (NUMERICAL) | **not re-run** | These are floating-point results, not certificates. Keep the label NUMERICAL and the "valid relaxation per fixed p" caveat. |
| 8a | Slack model: max min = ⌊N/6⌋ (NUMERICAL) | **confirmed** | Referee: every N from 12 to 30. |
| 8b | "max \|A\|+\|B\| with both non-empty = ⌊N/3⌋ for every N tested (13 ≤ N ≤ 42, **23 values**)" | **wrong as a pattern; inconsistent count** | Details below the table. |
| 8c | For 6 \| N every optimum is a translate | **confirmed** | N = 12, 18, 24. |
| 9 | Pure ℤ/N torsion values | **confirmed** | N = 8, 16, 20 → N/4; 9, 12, 15 → N/3; 10, 25 → N/5. |
| Conj | α + β ≤ 1/3 for non-null pairs (HEURISTIC) | **consistent with all data** | It implies B′, correctly. |

**Item 3, Lemma 2, the two errors:**
- (i) The statement is false for b = 0: I = 𝕋, J = ∅ is admissible. The note itself says so in §1. Add the hypothesis a, b > 0.
- (ii) Step 1 says that a > ½ gives I° + J° = 𝕋. That does not follow. The right reason is 2·I° = 𝕋, which meets the non-empty I° + J° and so violates W1.
- With (i) and (ii) fixed, the lemma is correct. Theorem 3 uses it only with lengths ≥ ¼, so Theorem 3 is unaffected.

**Item 4, Theorem 3.**
- Tao Thm 1.5 was verified against the arXiv text:
  - G is compact connected abelian; A, B are measurable.
  - µ(A), µ(B) and 1 − µ(A) − µ(B) are all ≥ ε.
  - µ(A +_δ B) ≤ µ(A) + µ(B) + δ, for δ sufficiently small depending on ε.
  - Conclusion: parallel Bohr sets φ⁻¹(I), φ⁻¹(J) with compact arcs, ε-close in symmetric difference.
  - A ≠ B is allowed.
- The note's paraphrase is accurate, so the "please check verbatim" caveat can be removed.
- The limit argument is correct:
  - Take ε_n → 0 slowly, so that δ₀(ε_n) ≥ 4η_n, and use µ(A +_δ B) ≤ m(A ⊕ B).
  - Pattern counts are L¹-continuous and pull-back invariant.
  - The arcs converge, and Lemma 2 applies with a, b ≥ ¼.
- **But** `route_3k4.md` Cor. 1 gives the *effective* bound sup min(α, β) ≤ 0.244487 (§1 item 5). So:
  - Theorem 3 is redundant.
  - The remark "an effective version needs quantitative Kneser stability on 𝕋" is wrong. The ℤ/p 3k−4 route gives it.
  - Keep at most the remark "min(α, β) ≥ ε₀ ⇒ (α+β)/2 < 1/4", and point to route_3k4 for the constants.

**Item 8b.**
- Referee exact SAT gives N = 15 → **4** and N = 21 → **6**, while ⌊N/3⌋ = 5 and 7. Witnesses for the other N were verified; N = 13, 14, 16–20, 22–24 agree with ⌊N/3⌋.
- The authors' list skips N = 15, 18, 21. The list has 18 values, not 23.
- Report the N ≡ 3 (mod 6) deficits, and fix the count. The conjecture α + β ≤ 1/3 is an upper bound, so it is unaffected.

## 4. Consistency between the notes and with `non_ld.md`

1. **Pattern names agree** across all four documents. I checked the dictionary:

   | route_structure | route_3k4 words | route_numerics | condition |
   |---|---|---|---|
   | W1 | 112 / 211 | AAB | (A+B) ∩ 2·A = ∅ |
   | W2 | 122 / 221 | ABB | (A+B) ∩ 2·B = ∅ |
   | W3 | 121 | ABA | (A+A) ∩ 2·B = ∅ |
   | W4 | 212 | BAB | (B+B) ∩ 2·A = ∅ |

   - `non_ld.md` Prop. 5.2 has P₂ = {W1, W4}, and its e-patterns are {W1, W2}.
   - Prop. 5.4 uses W1, W2 and degenerate W4.
   - Lemma P uses {W1, W2, W4}.

   **Recommendation:** put this table once in the paper and use W1–W4 throughout.

2. **σ notation clash:**
   - `route_3k4` uses σ_i = m{c_i(z) = c_i(z+½)}.
   - `route_structure` calls the same quantity q_i.
   - `route_structure` uses σ_B for what `problem_b.md` and `route_numerics` call σ₁.

   Use q_i for the agreement measures and σ₁ for the Problem B supremum.

3. **(Eq) versus Tao.** `route_structure` treats (Eq) as unverified, while `route_numerics` cites Tao Thm 1.5, which implies it (see §2 S2).

4. **Effective versus ineffective < 1/4.** `route_numerics` Thm 3 and its "effective version needs stability" remark conflict with `route_3k4` Cor. 1 (effective 0.24449). Keep the effective result. The "mean versus min" uniformity statements in `route_3k4` §0 item 9 and §7.3 need rewording (§1 item 5).

5. **Mutually consistent:**
   - the 1/6 values (slack ⌊N/6⌋, exact ⌊(p+1)/6⌋, Lemma P's (p+3)/6);
   - the barrier "pair bound < 1/5 ⇒ σ₁ < 1/5" (`route_numerics` Prop. 1, and `route_structure` §7.2 by the S3 mechanism);
   - S1 + Cor. 2 combined (each o ≥ 1/10, each sum ≥ 0.2237);
   - the S4 example versus Theorem 1. S4 violates W4, and Lemma P needs W4, so there is no conflict.

6. `non_ld.md` Prop. 5.4 and §5.5 (single colour ⌊N/6⌋; P₂ gives 1/5) agree with all three notes.

## 5. Must-fix list

1. **[APPLIED]** `route_numerics` Lemma 2: add a, b > 0, and replace the step-1 reason with "2·I° = 𝕋".
2. **[APPLIED]** `route_numerics` §0 item 8 and §4: max \|A\|+\|B\| is **not** ⌊N/3⌋ for N = 15 (4) and N = 21 (6). Also fix "23 values" (the list has 18).
3. **[APPLIED]** `route_numerics` Thm 3: mark it as superseded by `route_3k4` Cor. 1 (effective 0.24449). Delete "effective version needs Kneser stability". Remove the "please check verbatim" caveat, since the statement is verified.
4. **[APPLIED]** `route_3k4` Cor. 1: state the ratio-uniform effective bound sup min(α, β) ≤ 0.24449. Reword §0 item 9 and §7.3 to say "mean, not min".
5. **[APPLIED]** `route_3k4` Thm 1, step 1: state the relabelling loss (≤ 2aεp). For λ = 1, state that min(c₁, c_{λ′}) = c₁ for λ′ ∈ [0.9, 1), so a(1/5, λ′) = a(1/5).
6. **[APPLIED: downgraded, not checked]** `route_3k4` §2: downgrade the Candela–de Roton and Jing–Meng rows to "not re-checked by referee", or check them.
7. **[APPLIED]** `route_structure` S2: replace hypothesis (Eq) by Tao Thm 1.5 plus the bounded-frequency argument (§2 above). The strictness then becomes PROVED.
8. **[APPLIED]** `route_structure` S4: "W3 **and W4** fail". S3: "t = 1/3", not ±1/3.
9. **[APPLIED]** All notes: unify the notation (W1–W4; q_i versus σ₁).

**Status (2026-12-10, applied by the authors' side):** all nine must-fixes are applied to the three notes; nothing the referee marked correct was changed. Item 6 was resolved by downgrading (the two papers were not re-read). Summary: `README.md`; pointer in `non_ld.md` §5.6.

## 6. What can go into the paper, and with which label

| Result | Label for the paper |
|---|---|
| Lemma P (pairs, zero twist, 3(k_A + k_B) ≤ p + 3) | Lemma, proved |
| Lemma D (pair discretisation) | Lemma, proved (as Lemma 4.1) |
| Theorem 1 + Cor. 1 + Cor. 2: m(A ⊕ B) ≥ α + (1+a)β; **min(α, β) ≤ 0.24449 for every pattern-free pair**; LD*(3,1): o_A + o_B ≥ 0.2237 per colour, sum ≥ 1.1185 | Theorem, proved, using Grynkiewicz Thms 1.3 and 3.3 (verified). Apply must-fixes 4 and 5 first. |
| Theorem 2 (2/9, 3/10 under the pair 3k−4 conjecture with constant ½) | Proposition, conditional |
| S1 (each core ≥ 1/10) | Proposition, proved |
| S2 strictness (q₁ + q₂ > 1) | Proposition, proved after must-fix 7 |
| S3 (translate transfer to Problem B) | Proposition, proved |
| Prop. 1 of route_numerics (pairs ⊇ Problem B; barrier at 1/5) | Proposition, proved. Key framing result. |
| S4 (the Prop. 5.4 system is sharp at 1/4) and S5 (lossless descent) | Remarks/examples, proved |
| Lemma 2 (arcs) | Lemma, after must-fix 1 |
| Theorem 3 (Tao, ineffective) | Omit, or one-sentence remark |
| Pattern-subset minimality, rigidity, ℤ/p exact values, slack optima | Numerical observations (NUMERICAL), with the N = 15, 21 correction |
| LP/SDP pseudo-solutions | Remark: level-2 is proved in ℤ/N; level-3 and the SDP are numerical, not certificates |
| Nested case, full conjecture ⇒ exclusion (route_3k4 §6), conjecture α + β ≤ 1/3, (R) | Open problems/conjectures only |

**Bottom line.** No error changes a headline result. The unconditional results that can be published are:
- 0.24449 for balanced pairs, made ratio-uniform for min(α, β);
- 0.2237 per LD*(3,1) colour;
- each half-period core ≥ 1/10;
- the transfer lemma;
- the barrier "pair bound < 1/5 ⇒ σ₁ < 1/5".

LD*(3,1) itself remains open.
