# LD*(3,1) pairs: the structure route (joint colours, half-period cores, rigidity)

Scope: the open item of `non_ld.md` §5 / §7.3. A run-free LD*(3,1) on 𝕋 is a pair of balanced 5-colourings c₁, c₂ of 𝕋;
colour j is the pair (A_j, B_j) = (c₁⁻¹(j), c₂⁻¹(j)), m(A_j) = m(B_j) = 1/5, and every colour avoids the six non-constant
patterns (Prop. 5.3). This note tries the route that does **not** go through 3k−4: all five colours jointly, the
½-structure, the e-patterns, and rigidity ("optimal pairs are translates"). Companion note: `route_3k4.md` (3k−4 route).

Labels: **PROVED** (complete proof here; refereed results of other notes cited by name), **NUMERICAL** (exact SAT with the
exact slack criterion of `non_ld.md` §5.5, so SAT witnesses are genuine measurable colourings and UNSAT excludes cell
colourings at that resolution only), **HEURISTIC**, **CITED** (only in S2: Kneser 1956 Satz 2 / Tao, arXiv:1711.04337
Thm 1.5, the latter verified by the referee against the arXiv text).

**Refereed 2026-12-10** (`REVIEW.md` §2). Must-fixes 7, 8 and 9 are applied below: S2 strictness now unconditional
(Tao Thm 1.5 plus a bounded-frequency argument replaces hypothesis (Eq)); S4 says W3 **and** W4 fail; S3 says t = 1/3;
notation q_i (agreement measures) and σ₁ (Problem B supremum, formerly σ_B here).

**Outcome in one line.** LD*(3,1) is **not** excluded. What is new: (i) per-colour half-period structure o_A, o_B ≥ 1/10
*separately*; (ii) a transfer lemma: for every t, A_j ∩ (B_j − t) is a Problem B set at {±t, ±2t}, so "near-translate"
rigidity + Conjecture B′ would exclude LD*(3,1); (iii) the Prop. 5.4 constraint system is sharp at 1/4 by an explicit
example, and five colours solve it; (iv) numerically, **any three** of the four pattern classes already force 1/6 and
5-colour UNSAT, any two do not; single-colour optima are always translates; (v) the exact ℤ/p analogue is not easier.

---

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | **Prop. S1 (half-period cores).** Every colour (A, B) of a run-free LD*(3,1) on 𝕋 has o_A ≥ 1/10 **and** o_B ≥ 1/10, o_X := m(X ∩ (X+½)). Summing: c₁(z) = c₁(z+½) and c₂(z) = c₂(z+½) each on a set of measure ≥ 1/2 (Prop. 5.4 gave only o_A + o_B ≥ 1/5, i.e. the sum of the two measures ≥ 1) | PROVED |
| 2 | **Prop. S2 (joint count; strictness).** Σ_j m(A_j+B_j) ≤ 1 + q₁ + q₂ with q_i = m{c_i(z) = c_i(z+½)}; this is exactly the sum of Prop. 5.4 over colours (no joint gain). Moreover q₁ + q₂ > 1 strictly, via the equality case (Eq) of Kneser/Raikov | PROVED; strictness PROVED (CITED: Tao Thm 1.5 / Kneser Satz 2) |
| 3 | **Prop. S3 (translate transfer).** For every colour j and every t ∈ 𝕋, E := A_j ∩ (B_j − t) satisfies ±t, ±2t ∈ B_E (Problem B of `problem_b.md`). Hence m(A_j ∩ (B_j − t)) ≤ σ₁ (sup of Problem B sets; ≤ 0.23857 proved, = 1/6 under Conjecture B′). In particular: **Conjecture B′ + "some t with m(A_j ∩ (B_j − t)) > 1/6" ⇒ no run-free LD*(3,1)**. If c₂ = c₁(· − t), LD*(3,1) is exactly Problem B for c₁ | PROVED |
| 4 | **Prop. S4 (Prop. 5.4 is sharp).** The system "A+B, 2·A, 2·B pairwise essentially disjoint" (Prop. 5.4's hypotheses) has the solution A = {{10x} ∈ [0,¼)}, B = A + 1/20 with m(A) = m(B) = 1/4. So no argument using only those three disjointness relations goes below 1/4. The example violates **both** W3 and W4. Five-colour balanced solutions of that system exist (cells, N = 20, 30, 40) | PROVED (example); NUMERICAL (5 colours) |
| 5 | **Prop. S5 (descent is lossless).** If A, B are both ½-periodic, (A, B) satisfies the six patterns iff (2·A, 2·B) does, with the same measures. So every Kneser + half-core measure count for pairs is invariant under the doubling tower: the measure LP is feasible at o ≡ 1/5 for every colour, at every level | PROVED |
| 6 | **Pattern-subset minimality.** Write W1: (A+B)∩2A, W2: (A+B)∩2B, W3: (A+A)∩2B, W4: (B+B)∩2A (all patterns up to reversal). Any **three** classes: single-colour max min(\|A\|,\|B\|) = N/6 (N = 30) and 5-colour UNSAT (N = 20, 30, 40). Any **two** classes: 5-colour SAT (N = 20, 30, 40); single colour 0.2 to 0.33 | NUMERICAL |
| 7 | **Rigidity at the optimum.** Every single-colour pair with \|A\| = \|B\| = N/6 (all solutions enumerated, N = 12, 18, 24, 30, 36; also the unique optima at N = 20, 25) is a translate B = A + t. Just below the optimum, non-translates appear (about half of the solutions), all "hole-punched translates" | NUMERICAL |
| 8 | **ℤ/p exact analogue.** For x + w ≡ 2y (mod p) exactly, max min(\|A\|,\|B\|) = ⌊(p+1)/6⌋ for every prime 11 ≤ p ≤ 53; balanced 5-colourings UNSAT for p ∈ {11, 13, 17, 23} (p = 19, 29: time limit). Counting gives only (p+1)/4 there (no ½), so this analogue is **not easier**; it is a 3k−4 problem | NUMERICAL |
| 9 | **Not achieved:** exclusion of LD*(3,1); any density bound for pairs below 1/4 by structural means; a proof of the rigidity in #3 | open |

---

## 1. Notation

D(x) = 2x on 𝕋; for X ⊂ 𝕋, 2·X = D(X) and m(2·X) = m(X ∪ (X+½)) = 2m(X) − o_X (`problem_b.md` §2). X⁰ := X ∩ (X+½) is the
½-periodic core, m(X⁰) = o_X, and X⁰ = D⁻¹(D(X⁰)). All sumsets are essential sumsets / density-point sets as in `problem_b.md`
Lemma 1 and Theorem A; the bookkeeping is identical and not repeated.

For one colour (A, B) the six patterns of Prop. 5.3 (x, y, w with x + w = 2y; y is the midpoint) are, up to reversal x ↔ w:

| class | word(s) | condition |
|---|---|---|
| W1 | (1,1,2), (2,1,1) | (A+B) ∩ 2·A = ∅ |
| W2 | (1,2,2), (2,2,1) | (A+B) ∩ 2·B = ∅ |
| W3 | (1,2,1) | (A+A) ∩ 2·B = ∅ |
| W4 | (2,1,2) | (B+B) ∩ 2·A = ∅ |

The degenerate case x = w of W3 (or W4) gives A ∩ (B + {0, ½}) null, so 2·A ∩ 2·B = ∅. In the language of the task: P₂ of
`non_ld.md` Prop. 5.2 is {W1, W4}; the "e-patterns" are W1, W2; Prop. 5.4 uses W1, W2 and the degenerate case of W3/W4.

## 2. Prop. S1: each core is at least 1/10 (PROVED)

**Proposition S1.** Let (A, B) satisfy W1, W2 and 2·A ∩ 2·B = ∅ on 𝕋, with α = m(A), β = m(B). Then

  o_B ≥ min(3α + 3β − 1, (2α + 4β − 1)/2), and symmetrically o_A ≥ min(3α + 3β − 1, (4α + 2β − 1)/2).

For a balanced LD*(3,1) colour (α = β = 1/5): **o_A ≥ 1/10 and o_B ≥ 1/10**.

*Proof.* A + B, 2·A, 2·B are pairwise disjoint (W1, W2 and 2·A ∩ 2·B = ∅), so

  m(A+B) + (2α − o_A) + (2β − o_B) ≤ 1.  (∗)

*Case o_A = 0.* Raikov gives m(A+B) ≥ min(1, α + β); the value 1 is impossible in (∗), so 3α + 3β − o_B ≤ 1.
*Case o_A > 0.* A⁰ + B ⊂ A + B, and A⁰ + B = D⁻¹(D(A⁰) + D(B)): "⊂" is clear; if 2z = s + 2y with s ∈ D(A⁰), y ∈ B, then
2(z − y) = s, so z − y ∈ D⁻¹(s) ⊂ A⁰, because A⁰ = D⁻¹(D(A⁰)) is a full preimage. D preserves Haar measure, m(D(A⁰)) = o_A and
m(D(B)) = 2β − o_B, so Raikov on 𝕋 gives m(A+B) ≥ min(1, o_A + 2β − o_B). Again 1 is impossible in (∗), so
o_A + 2β − o_B + 2α − o_A + 2β − o_B ≤ 1, i.e. o_B ≥ (2α + 4β − 1)/2.
The bound for o_A is the same argument with D(B⁰) + D(A). For α = β = 1/5 the two cases give o_B ≥ 1/5 and o_B ≥ 1/10. ∎

**Corollary S1′.** Summing over the five colours, m{z : c₁(z) = c₁(z+½)} = Σ_j o_{A_j} ≥ 1/2, and the same for c₂. (Prop. 5.4
gives only the sum ≥ 1; `route_3k4.md` Cor. 2 gives the sum ≥ 1.1185. The two results combine: each o ≥ 1/10 and each
o_A + o_B ≥ 0.2237.) This is the pair analogue of `problem_b.md` Cor. A4.

Remark. S1 is a structure statement, not a density bound: with α = β = μ it reads o ≥ (6μ − 1)/2, which is ≤ μ for μ ≤ 1/4.

## 3. Prop. S2: the joint count adds nothing, except strictness (PROVED / conditional)

Put S₁(t) = {c₁(t/2), c₁(t/2 + ½)}, S₂(t) likewise (1 or 2 colours). Then t ∈ 2·A_j ⇔ j ∈ S₁(t), and 2·A_j ∩ 2·B_j = ∅ says
S₁(t) ∩ S₂(t) = ∅ a.e. — pointwise: **c₂(x) ∉ {c₁(x), c₁(x+½)} for a.e. x**. W1, W2 say j ∉ S₁(t) ∪ S₂(t) whenever t ∈ A_j + B_j. So

  #{j : t ∈ A_j + B_j} ≤ 5 − |S₁(t)| − |S₂(t)|, and integrating, Σ_j m(A_j + B_j) ≤ 5 − (2 − q₁) − (2 − q₂) = 1 + q₁ + q₂.

This is literally the sum over j of Prop. 5.4's count, so the partition structure gives **no** gain at the measure level
(the 5×5 matrices M(t)_{jk} = 1_{A_j} * 1_{B_k}(t) are 1/5 × doubly stochastic with ≥ 2 forced zeros on the diagonal; such
matrices exist, e.g. permutation matrices, so no pointwise contradiction either).

**Strictness (PROVED; CITED: Tao Thm 1.5 / Kneser Satz 2).** (Eq): *if A, B ⊂ 𝕋 are measurable with positive measure and
m(A ⊕ B) = m(A) + m(B) < 1 (essential sumset A ⊕ B = {1_A * 1_B > 0}), then A = χ⁻¹(I), B = χ⁻¹(J) up to null sets for a
character χ(x) = nx and arcs I, J.* This is the equality case of Kneser 1956, Satz 2; for measurable sets and the essential
sumset it follows from Tao, arXiv:1711.04337, Thm 1.5 (referee, `REVIEW.md` §2), as follows.
- For every δ > 0, A +_δ B := {1_A * 1_B ≥ δ} ⊂ A ⊕ B, so m(A +_δ B) ≤ m(A) + m(B) + δ. The measure hypotheses of Tao
  Thm 1.5 hold with ε ≤ min(m(A), m(B), 1 − m(A) − m(B)). Hence for every small ε there are k_ε ≠ 0 and compact arcs I_ε, J_ε
  with m(A Δ φ_{k_ε}⁻¹(I_ε)) ≤ ε and m(B Δ φ_{k_ε}⁻¹(J_ε)) ≤ ε, where φ_k(x) = kx.
- **The frequencies are bounded.** If |k_ε| → ∞ along a sequence, then 1_{φ_k⁻¹(I_ε)} − m(I_ε) → 0 weakly (its non-zero Fourier
  coefficients live on kℤ ∖ {0}), and |m(I_ε) − m(A)| ≤ ε, while ‖1_A − 1_{φ_k⁻¹(I_ε)}‖₁ → 0. So 1_A would be a.e. constant, contradicting 0 < m(A) < 1.
- So along a subsequence k_ε = k is fixed, and by compactness the arcs converge: I_ε → I, J_ε → J (endpoints). Then
  m(A Δ φ_k⁻¹(I)) = 0 and m(B Δ φ_k⁻¹(J)) = 0, which is (Eq) with χ = φ_k.

Then q₁ + q₂ > 1:
if q₁ + q₂ = 1, the bounds m(A_j + B_j) ≥ 2/5 + |o_{A_j} − o_{B_j}| (§2) and o_{A_j} + o_{B_j} ≥ 1/5 force equality everywhere:
o_{A_j} = o_{B_j} = 1/10 and m(A_j + B_j) = 2/5. By (Eq) A_j = χ⁻¹(I) with m(I) = 1/5; for n even A_j is ½-periodic
(o = 1/5), for n odd A_j + ½ = χ⁻¹(I + ½) is disjoint from A_j (o = 0). Neither is 1/10. ∎
So (Eq) is not a hypothesis, and the strictness is unconditional. A quantitative version needs a stability form of (Eq) at doubling 2 + δ with explicit δ on 𝕋, which is not available
(tmap barrier of `stability-inverse-theorems`). `route_3k4.md` gets the quantitative q₁ + q₂ ≥ 1.1185 by 3k−4 input instead.

## 4. Prop. S3: translate transfer to Problem B (PROVED)

**Proposition S3.** Let (A, B) satisfy W1–W4, t ∈ 𝕋, E := A ∩ (B − t). Then E has no x, y, w (density points) with
x + w − 2y ∈ {t, −t, 2t, −2t}. So m(E) ≤ σ₁, the supremum of Problem B sets (`problem_b.md`; σ₁ ≤ 0.23857 by
`freiman_circle.md` Thm 4.2 applied to the two twists t, 2t; σ₁ = 1/6 under Conjecture B′). For t ∈ {0, ½} the set E is null.

*Proof.* E ⊂ A and E + t ⊂ B, and each pattern is monotone in the sets. For x, y, w ∈ E:
x + (w + t) = 2y is W1 (x ∈ A, y ∈ A, w + t ∈ B), so x + w − 2y = −t is excluded;
x + (w + t) = 2(y + t) is W2, excluding x + w − 2y = t;
x + w = 2(y + t) is W3, excluding x + w − 2y = 2t;
(x + t) + (w + t) = 2y is W4, excluding x + w − 2y = −2t. ∎

**Consequences.**
- If c₂ = c₁(· − t) (LD(3,1) shape), each A_j is a Problem B set at {±t, ±2t}: LD*(3,1) restricted to translates is exactly
  Problem B for c₁, hence inherits the 0.23857 bound and the conditional exclusion of `ld_families.md` §3 item 3.
- The per-colour shift t_j may differ between colours; nothing requires a common t.
- **Reduction of the full problem.** Conjecture B′ (σ₁ = 1/6) plus the *weak rigidity statement*
  (R) *every balanced colour of a run-free LD*(3,1) has some t with m(A ∩ (B − t)) > 1/6*
  excludes LD*(3,1). For the six-colour extremisers m(A ∩ (B − t)) = m(A) for t = 1/3 (B − 1/3 = A; or the appropriate dilate).
  (R) is a stability statement: "B agrees with a translate of A on more than 5/6 of A". Numerically it holds at every
  optimum (§6.2), but I have no proof. Fourier: max_t m(A ∩ (B − t)) ≥ (Σ_n |Â(n)|² |B̂(n)|²)/(Σ_n |Â(n)||B̂(n)|) is the only
  generic lower bound and is far too weak (it gives order 1/25).
- For fixed t the sets E_j(t) = A_j ∩ (B_j − t) are disjoint, all Problem B at the **same** twist t, and cover
  κ(t) := m{x : c₂(x + t) = c₁(x)}, with ∫ κ = 1/5. So every t gives a *partial* 5-colouring solving Problem B on a set of
  measure κ(t). LD*(3,1) exists only if Problem B has partial solutions with κ(t) < 1 in a way that the t-slices are
  inconsistent; κ ≡ 1 at one t would be LD(3,1).

## 5. Props. S4, S5: why measure counting cannot finish (PROVED)

**Proposition S4.** Let A = {x : {10x} ∈ [0, ¼)}, B = A + 1/20 = {x : {10x} ∈ [½, ¾)}. Then m(A) = m(B) = 1/4 and A + B,
2·A, 2·B are pairwise disjoint, and A ∩ (B + {0, ½}) = ∅.
*Proof.* With y = 2x, {10x} = {5y}, so 2·A = {{5y} ∈ [0, ¼)}, 2·B = {{5y} ∈ [½, ¾)}. A + B = {{10z} ∈ [½, 1)}
= {{5z} ∈ [¼, ½) ∪ [¾, 1)}. The three sets are disjoint and have total measure 1. A ∩ (B + ½): B + ½ = B (10·½ ∈ ℤ),
and A ∩ B = ∅. ∎
So Prop. 5.4's hypotheses alone allow density 1/4 exactly (the Kneser bound is attained); any improvement must use W3 or W4
beyond the degenerate case. Here **W3 and W4 both fail**: A + A = {{5z} ∈ [0,¼) ∪ [½,¾)} ⊇ 2·B, and
B + B = {{10z} ∈ [0,½)} ⊇ 2·A. (So the example does not conflict with Lemma P of `route_3k4.md`, which uses W4.) NUMERICAL complement: the same system with
five balanced colours is **SAT** at N = 20, 30, 40, and the single-colour optimum is 4/20, 6/30, 10/40
(`structure_kneser_triple.py`, `RESULTS_kneser_triple.txt`).

**Proposition S5 (lossless descent).** If A = D⁻¹(a), B = D⁻¹(b), then (A, B) satisfies a given pattern class iff (a, b) does,
and m(A) = m(a), m(B) = m(b).
*Proof.* D maps a triple x + w = 2y of (A, B) to a triple 2x + 2w = 2(2y) of (a, b) with the same fibre labels.
Conversely, let x′ + w′ = 2y′ be a triple of (a, b) (density points). Pick any x ∈ D⁻¹(x′), w ∈ D⁻¹(w′), y ∈ D⁻¹(y′); they lie in
the corresponding full preimages A or B. Then 2(x + w − 2y) = 0, so x + w − 2y ∈ {0, ½}; in the second case replace x by
x + ½, which is still in the same preimage. Density points lift to density points since D is a local isometry up to
scaling. ∎
Consequence: an LD*(3,1) solution with c₁, c₂ both ½-periodic descends to one with the same measures; all measure
inequalities built from Raikov, the cores o_X and translate disjointness are satisfied at o ≡ 1/5 by such a tower. This is
the pair version of the barrier recorded in `problem_b.md` §2 and `conjecture_b_prime.md` (LP supremum 1/4).

## 6. Numerics (NUMERICAL)

All with `nice -n 10`, ≤ 3 processes, CaDiCaL via python-sat (scratch venv; `pip install python-sat`).

### 6.1 Which patterns are needed (`structure_subsets.py`, `RESULTS_subsets_*.txt`)

| classes | single colour max min, N = 30 | 5 colours, N = 20 / 30 / 40 |
|---|---|---|
| W1 or W2 | 7 (0.233) | SAT |
| W3 or W4 | 10 (0.333) | SAT |
| W1+W2 (e-patterns) | 7 | SAT |
| W3+W4 | 7 | SAT |
| W1+W3, W1+W4 (= P₂), W2+W3, W2+W4 | 6 (0.200) | SAT |
| any three | **5 (1/6)** | **UNSAT** |
| all four | 5 | UNSAT |
| Prop. 5.4 system (W1+W2+degenerate W3/W4) | 4/20, 6/30, **10/40 = 1/4** | SAT |

Up to the symmetry A ↔ B there are two essentially different triples: {W1, W2, W4} (the set used by Lemma P of
`route_3k4.md`) and {W1, W3, W4}. So an exclusion proof may drop any one class. Every triple contains one of W1, W2 and one of W3, W4,
and since every pair is SAT, all three classes of the triple are needed (at these resolutions).

### 6.2 Rigidity (`structure_rigidity.py`)

All single-colour solutions with \|A\| = \|B\| = k (cell 0 ∈ A):

| N, k | solutions | translates B = A + t | reflections B = t − A | other |
|---|---|---|---|---|
| 12, 2 | 6 | 6 | 0 | 0 |
| 18, 3 | 8 | 8 | 0 | 0 |
| 20, 3 | 12 | 12 | 0 | 0 |
| 24, 4 | 14 | 14 | 0 | 0 |
| 25, 4 | 8 | 8 | 0 | 0 |
| 30, 5 | 12 | 12 | 0 | 0 |
| 36, 6 | 24 | 24 | 0 | 0 |
| 30, 4 | 268 | 124 | 16 | 128 |
| 35, 5 | 132 | 52 | 0 | 80 |
| 36, 5 | 720 | 260 | 140 | 320 |
| 40, 6 | 168 | 48 | 0 | 120 |
| 42, 6 | 724 | 244 | 48 | 432 |
| 48, 7 | 1680 | 476 | 308 | 896 |

At k = ⌊N/6⌋ with 6 | N or N ∈ {20, 25} every solution is a translate (t = N/3, 2N/3, or the dilated versions:
arcs, ½-periodic and ¼-periodic pull-backs of arcs, e.g. N = 24: A = {0,6,12,18}, B = A + 2). Below the optimum the
"other" solutions are translates with one cell moved (e.g. N = 40: A = {34,…,39,0} minus one, B = [8, 13]); max_t \|A ∩ (B − t)\|
was not tabulated, but every listed example has overlap ≥ k − 1. This supports (R) of §4 but says nothing about density 1/5,
where no solutions exist at these N.

### 6.3 ℤ/p exact analogue (`structure_zp_sat.py`)

Exact x + w ≡ 2y (mod p), all six patterns, single colour: max min(\|A\|,\|B\|) = 2, 2, 3, 3, 4, 5, 5, 6, 7, 7, 8, 9 for
p = 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, i.e. **⌊(p+1)/6⌋** in every case; witnesses are APs of a common difference
(e.g. p = 29: A = {0,2,…,8}, B = {20,…,28}). Five colours with class sizes ⌊p/5⌋ or ⌈p/5⌉: UNSAT for p = 11, 13, 17, 23
(p = 19, 29 not finished in 300 s). For p ≥ 31 the single-colour value is below ⌊p/5⌋, so the five-colour problem is trivially
UNSAT there *if* ⌊(p+1)/6⌋ holds.
Why this is not a simpler route: in ℤ/p (p odd) |2·A| = |A|, so the Prop. 5.4 count gives only 4k ≤ p + 1; there is no ½ to
exploit. The value (p+1)/6 is a genuine 3k−4 statement (compare Lemma 3.1 of `freiman_circle.md`, (p+3)/6, and Lemma P of
`route_3k4.md`). Also, exact ℤ/N with 3 | N is degenerate (A ⊂ 1 + 3ℤ, B ⊂ 2 + 3ℤ has density 1/3), so the transfer to 𝕋
must go through primes with slack (`freiman_circle.md` Lemma 4.1 / `route_3k4.md` Lemma D), which is the 3k−4 route.

## 7. Where it is stuck, and what would close it

1. **Measure level is exhausted.** S2 shows that the partition adds nothing to the per-colour counts; S4 shows the Prop. 5.4
   system is sharp at 1/4; S5 shows that all half-core refinements are invariant under the doubling tower. So, as for Problem B,
   only non-measure input (3k−4 / inverse theorems, or rigidity) can go below 1/4.
2. **Rigidity would reduce LD*(3,1) to Problem B, not exclude it.** By S3, the strongest structural statement one can hope for
   (B ≈ A + t) lands exactly in Problem B / Conjecture B′, which is itself open (proved: 0.23857; conditional on the ℤ/p 3k−4
   conjecture: < 1/5, `ld_families.md` §3). So the structure route can at best give: *LD*(3,1) is excluded under Conjecture B′
   + (R)*, or under (Z) + (R′) where (R′) is (R) with 1/6 replaced by the threshold window of `freiman_circle.md` Thm 4.4.
   That is a conditional result, as for LD(3,1).
3. **The minimal open problem** (NUMERICAL evidence §6.1): *if A, B ⊂ 𝕋 satisfy any three of W1–W4, then
   min(m(A), m(B)) ≤ 1/6.* With {W1, W2, W4} this is the statement Lemma P of `route_3k4.md` proves under strong 3k−4
   structure. The other triple {W1, W3, W4} (2·A misses B + (A ∪ B), 2·B misses A + A) has not been analysed.
4. **Joint colours** gave strictness only (S2). A genuinely joint argument would have to use the pointwise rule
   c₂(x) ∉ {c₁(x), c₁(x+½)} together with sumset structure; I found no such argument.

## Scripts (`scripts/ld_star_pairs/`)

| file | purpose |
|---|---|
| `structure_subsets.py` | single-colour optimum and 5-colour SAT for every subset of the classes W1–W4 (cells, exact slack); `RESULTS_subsets_single30.txt`, `RESULTS_subsets_multi{20,30,40}.txt` |
| `structure_kneser_triple.py` | the Prop. 5.4 system alone (W1, W2, 2·A ∩ 2·B = ∅); `RESULTS_kneser_triple.txt` |
| `structure_rigidity.py` | enumerates all single-colour pairs of given size and classifies translates / reflections / other (§6.2) |
| `structure_zp_sat.py` | exact ℤ/N analogue (no slack): single-colour optimum and balanced k-colourings, witnesses re-checked (§6.3) |

## How the technique map (tmap) was used

- Useful queries: `tmap search "... five colour partition ... forbidden 3-term progressions across fibres" --goal nonexistence`
  (found `sat-encoding-with-symmetry-breaking`, `sawin-style-model-processes`), `--goal structure` on "sumset A+B disjoint from 2A,
  stability" (found `stability-inverse-theorems`, `kneser-compact`, `sumset-dilate-disjointness-count`, `continuous-3k-4`).
  `tmap show sumset-dilate-disjointness-count` and `kneser-compact` gave the barriers (pull-back invariance, LP stuck at 1/4)
  *before* I spent time on joint measure counts; that predicted S2/S5 correctly. The `kneser-compact` entry already had the
  sibling agent's log for pairs, which avoided duplicating its count.
- Missing: (a) no entry for "equality case of Raikov on 𝕋" with a checked reference (needed for S2 strictness); (b) no entry for
  "translate transfer / overlap with a translate" (S3: monotonicity of pattern systems in the sets, reduce a pair problem to a
  single-set problem via A ∩ (B − t)); (c) no entry on "pattern-subset minimality via SAT" as a diagnostic for which hypotheses a
  proof must use; (d) `tmap search` mixes in irrelevant discrepancy entries for "circle" queries.
- Suggested additions: entry `translate-overlap-transfer` (S3, with the Problem B link); entry `raikov-equality-case` (with a
  verified source); an example under `sat-encoding-with-symmetry-breaking` for constraint-subset minimality; under
  `lossless-character-pullback`, the pair version S5.
- Logged: `sumset-dilate-disjointness-count` (partial), `sat-encoding-with-symmetry-breaking` (worked),
  `discretisation-at-prime-resolution` (failed: ℤ/p not easier), `stability-inverse-theorems` (idea), `lossless-character-pullback`
  (failed as an exclusion tool).

## Чего не хватило в карте (proposed entries)

1. **id `translate-overlap-transfer`** — *Translate-overlap transfer: pair pattern systems → single-set problems.*
   Statement: if a pattern system on pairs (A, B) is monotone in the sets and becomes a single-set system with twist set T(t)
   when B = A + t, then E_t := A ∩ (B − t) satisfies the single-set system at T(t) for every t; hence
   max_t m(A ∩ (B − t)) ≤ σ(single-set problem). For LD*(3,1): T(t) = {±t, ±2t} (Problem B).
   Barriers: it only bounds overlaps, never m(A) itself; useless without a lower bound on max_t m(A ∩ (B − t))
   (a rigidity/stability input); the generic Fourier lower bound is of order m(A)m(B). Lands in the single-set problem,
   which may itself be open. Example: `route_structure.md` S3.
2. **id `raikov-equality-case`** — *Equality in Raikov/Kneser on connected compact groups.*
   Statement: m(A+B) = m(A) + m(B) < 1 with A, B of positive measure forces A = χ⁻¹(I), B = χ⁻¹(J) (a.e.) for a continuous
   character χ and arcs I, J (reference: Kneser 1956, Satz 2; for measurable sets via Tao arXiv:1711.04337 Thm 1.5 + bounded frequencies, S2). Use: exclude exact extremal points of measure
   LPs by parity of the dilation (o_A ∈ {0, m(A)} for rank-one Bohr sets on 𝕋).
   Barriers: qualitative only; quantitative stability known only for doubling 2 + δ₀ with tiny δ₀ (Christ, Candela–de Roton),
   so it gives strict inequalities but no explicit gain. Example: `route_structure.md` S2 (q₁ + q₂ > 1).
3. **id `constraint-subset-minimality-sat`** — *SAT diagnostic: which hypotheses must a proof use?*
   Statement: run the finite (cell) version for every subset of the constraint classes; minimal UNSAT subsets name what any
   proof must use, SAT subsets with explicit witnesses are barriers (often liftable to genuine measurable examples).
   Barriers: finite resolution only; minimality at small N may fail at large N; no information on which *argument* works.
   Example: LD*(3,1) — any three of W1–W4 UNSAT, any two SAT; Prop. 5.4 system sharp at 1/4 (`route_structure.md` §6.1, S4).
4. **Example to add under `lossless-character-pullback`:** pair version (S5): ½-periodic (A, B) descend to (2·A, 2·B) with the
   same measures and the same six patterns, so all half-core measure counts for pairs are tower-invariant (LP stuck at 1/4).
5. **Barrier to add under `discretisation-at-prime-resolution`:** the exact ℤ/p analogue of a circle problem loses the ½-period
   gain (|2·A| = |A|): for LD*(3,1) pairs counting gives (p+1)/4 while the truth is ⌊(p+1)/6⌋ (p ≤ 53), so ℤ/p is not a
   simpler model; it is a 3k−4 problem.
