# LD*(3,1) pairs: summary of the follow-up (2026-12-10)

**Problem.** `non_ld.md` §5 (Props. 5.3, 5.4, §5.5). A run-free LD*(3,1) on 𝕋 is a pair of balanced 5-colourings c₁, c₂.
Colour j is a pair (A_j, B_j) = (c₁⁻¹(j), c₂⁻¹(j)) with m(A_j) = m(B_j) = 1/5 that avoids four pattern classes:
W1 (A+B)∩2·A, W2 (A+B)∩2·B, W3 (A+A)∩2·B, W4 (B+B)∩2·A. Prop. 5.4 gives the Kneser ceiling 1/4. Question: is LD*(3,1) excluded?

Notes: `route_3k4.md` (ℤ/p 3k−4 route), `route_structure.md` (cores, transfer, rigidity), `route_numerics.md` (LP/SDP, exact
optima). Referee report: `REVIEW.md`; all must-fixes applied. Notation: o_X = m(X ∩ (X+½)), q_i = m{c_i(z) = c_i(z+½)},
σ₁ = sup of Problem B sets.

## Results after review

| Result | Where | Label |
|---|---|---|
| Lemma P: zero-twist pair finishing lemma in ℤ/p, 3(\|A\|+\|B\|) ≤ p + 3 (uses W1, W2, W4) | 3k4 §3 | PROVED |
| Lemma D: pair discretisation | 3k4 §4 | PROVED |
| Thm 1: m(A⊕B) ≥ α + (1+a)β; balanced pairs μ ≤ **0.24449**; **min(α, β) ≤ 0.24449 for every pair** | 3k4 §5 | PROVED (CITED: Grynkiewicz arXiv:2402.15028 Thms 1.3, 3.3) |
| Cor. 2: each LD*(3,1) colour o_A + o_B ≥ **0.2237**; q₁ + q₂ ≥ **1.1185** | 3k4 §5 | PROVED |
| S1: o_A ≥ 1/10 and o_B ≥ 1/10 separately | structure §2 | PROVED |
| S2: joint count gives no gain; q₁ + q₂ > 1 strictly | structure §3 | PROVED (CITED: Tao Thm 1.5 / Kneser Satz 2) |
| S3: A ∩ (B − t) is a Problem B set at {±t, ±2t} | structure §4 | PROVED |
| Prop. 1: (E, E+d) admissible ⇔ E is Problem B at ±d, ±2d | numerics §1 | PROVED |
| S4: Prop. 5.4 system sharp at 1/4 (example violates W3 and W4); S5: lossless descent | structure §5 | PROVED |
| Lemma 2: arcs with a, b > 0 have 3(a+b) ≤ 1 | numerics §2 | PROVED (corrected) |
| Thm 2: 2/9 and o_A + o_B ≥ 3/10 under the pair 3k−4 conjecture for \|A+B\| ≤ \|A\| + 1.5\|B\| − 3 | 3k4 §6 | PROVED, conditional |
| Any three of W1–W4 force 1/6 and 5-colour UNSAT, any two SAT; optima are translates; ℤ/p exact ⌊(p+1)/6⌋ | structure §6 | NUMERICAL |
| Slack optima ⌊N/6⌋; LP 1/2, 1/3; SDP tracks ⌊p/4⌋ | numerics §3–4 | NUMERICAL |
| Full Conj. 1.2 + nested case ⇒ exclusion; α + β ≤ 1/3 for non-null pairs; rigidity (R) | 3k4 §6, numerics §4, structure §4 | HEURISTIC / open |

## Refuted or corrected

- "max |A|+|B| (both non-empty) = ⌊N/3⌋ for every N": false at N = 15 (4) and N = 21 (6); the list had 18 values, not 23.
- Lemma 2 as first stated (false for b = 0; wrong reason in step 1).
- `route_numerics` Thm 3 (ineffective c < 1/4) is superseded by the effective 0.24449; the claim "an effective version needs
  Kneser stability on 𝕋" is wrong (the ℤ/p route gives it).
- "No uniform bound below 1/4" holds only for the mean (α+β)/2, not for min(α, β).
- (Eq) is a theorem, not a hypothesis.

## Main barrier

Prop. 1 of `route_numerics.md`: a single pair contains Problem B (take B = E + d). Any bound min(α, β) < 1/5 for one pair
would prove σ₁ < 1/5, the open D = 1 gap. So one colour at a time cannot exclude LD*(3,1). An exclusion must use that the
five pairs (A_j, B_j) partition 𝕋 × {1,2}. So far the partition gives only the sums of per-colour bounds (S2). Measure
counting is exhausted at 1/4 (S4, S5).

## Open directions

1. A genuinely 5-colour argument: the pointwise rule c₂(x) ∉ {c₁(x), c₁(x+½)} combined with sumset structure.
2. Lemma P for excess r ∈ [k/2, k] (the nested half-shift case); with Grynkiewicz Conj. 1.2 this would exclude LD*(3,1).
3. Rigidity (R): some t with m(A ∩ (B − t)) > 1/6. With Conjecture B′ this would exclude LD*(3,1) (S3).
4. The triple {W1, W3, W4}: prove min ≤ 1/6 (the minimal open problem, structure §7.3).
5. Better A ≠ B constants in ℤ/p at density 1/5 (a > 0.1185). Each gain transfers directly via Thm 1.
