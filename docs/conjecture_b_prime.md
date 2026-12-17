# Conjecture B′: four attacks, what they prove, and where each one stops

> **v1.7 note (2026-12-17).** Λ(5,3) < ∞ was proved by Y. Lavi ([doi:10.5281/zenodo.25309371](https://doi.org/10.5281/zenodo.25309371)) by a route that does not go through this note: his Prop. 2.2 handles four *untwisted* sets on a connected group, where Tao's inverse theorem is needed only at exact Kneser equality. The questions here (Problem B, Conjecture B′, σ₁ < 1/5) remain open in their own right but are no longer needed for Λ(5,3). See `docs/lavi_review.md`.

Scope: Conjecture B′ of `problem_b.md` §5. Let E ⊂ 𝕋 = ℝ/ℤ be measurable, d ∈ 𝕋, and S := {±d, ±2d} ⊂ B_E, so that (up to null sets) there are no x, y, w ∈ E with x + w − 2y ∈ S ("E is admissible at d"). The conjecture is m(E) ≤ 1/6. Before this note the best proved bound was 1/4 (Theorem A).

Labels: **PROVED** means a complete proof is given here (cited theorems are named). **NUMERICAL** means exact computer search (scripts in `scripts/conjecture_b_prime/`, raw output in its `RESULTS.txt`). **HEURISTIC** and **FALSE** are as stated. This note has not been refereed.

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | The iterated inequality of `problem_b.md` §2, 5μ_k − 2μ_{k+1} + m(D^kE) ≤ 1 for all k ≥ 0 (there it was only sketched) | **PROVED** (Prop. 2.2) |
| 2 | A new cross inequality (M1): μ_1 + m(D²E) + 2m(DE) ≤ 1 when μ_1 > 0 | **PROVED** (Prop. 2.3) |
| 3 | The LP of everything in rows 1–2, together with Theorem A and the trivial relations, has supremum exactly **1/4**: attained when truncated, approached by slowly decaying chains when infinite. So these tools give no improvement on 1/4 | **PROVED** (exact rational LP plus explicit chains; the reason is pull-back invariance) |
| 4 | Candidate lemma m(2E + S) ≥ 4m(E), which would give 1/6 | **FALSE** (counterexample: a 6-fold pull-back of an arc, d = 1/9) |
| 5 | **Reduction to the 3k−4 regime.** If an admissible E has m(E) = μ > 1/5, then some admissible A (for another d) has m(A) = μ, is not ½-periodic, has m(A ∩ (A+½)) ≥ (6μ−1)/2, and has m(A+A) < 1 − 2μ < 3μ. For μ = 1/5 the same holds with m(A+A) < 3/5 | **PROVED** (Prop. 2.5) |
| 6 | Consequence for Problem B: it has no solution on 𝕋 if no admissible A with m(A) = 1/5 has m(A+A) < 3m(A) | **PROVED** (reduction) |
| 7 | Riesz–Sobolev / Baernstein–Taylor rearrangement: it bounds T_E from above, but the problem needs a lower bound. The reverse inequality T_E ≥ T_{E*} is false | **FALSE** as a route (counterexample) |
| 8 | Fourier: T̂_E(r) = Ê(r)² \overline{Ê(2r)}. Vanishing at 4 points of a non-negative continuous function gives only a trivial bound | no bound (remark) |
| 9 | A discrete Theorem A in ℤ/N via Kneser's theorem: |E| ≤ (N + 2β_N)/6. For even N this gives the recursion α(N) ≤ (N + 4α(N/2))/6, which does not close | **PROVED**; does not settle anything |
| 10 | Every maximum admissible set (\|E\| = ⌊N/6⌋, all δ) for 12 ≤ N ≤ 100 is a **dilated arc pull-back**: u·(E mod t) is a cyclic interval, where t is the period of E and u is a unit | **NUMERICAL** (exact, complete enumeration) |
| 11 | Sets of size ⌊N/6⌋ − 1 (N ≤ 60) are extendable, or a dilated arc pull-back, or two near-antipodal arcs of unequal lengths, i.e. "mixed" sets | **NUMERICAL** (exact); the reading as stability is HEURISTIC |

**Bottom line.**
- **No rigorous constant c < 1/4 was obtained. The target c < 1/5 is not reached.**
- Row 3 explains why every inequality of the "Kneser + translates + dyadic cores" type is stuck at 1/4: such systems are invariant under pull-back by doubling. A set of measure 1/4 at every dyadic level is consistent with all of them.
- What *is* new and rigorous is the reduction in rows 5–6. The ≥ 1/5 regime is forced into doubling < 3, which is the continuous Freiman 3k−4 regime on 𝕋, for a set that is not ½-periodic. Closing c < 1/5, or Problem B on 𝕋, is now equivalent to an inverse theorem in that regime for density ≈ 1/5. The published continuous 3k−4 theorems on 𝕋 that we know of (Bilu 1998; Candela–de Roton 2019) assume much smaller density; this was not checked exhaustively.

---

## 1. Conventions (PROVED bookkeeping)

- E° is the set of Lebesgue density points of E lying in E. Fix a σ-compact E' ⊂ E° of full measure in E.
- All sumsets below are **pointwise** sumsets of σ-compact sets, so they are σ-compact and measurable.
- Lemma 1 of `problem_b.md` says that x + w − 2y ∉ S for all x, y, w ∈ E°. We use only this pointwise statement.
- **Raikov–Macbeath–Kneser** (Raikov 1939 for 𝕋): m(X+Y) ≥ min(1, m(X) + m(Y)) for σ-compact X, Y ⊂ 𝕋.
- D is the doubling map z ↦ 2z. g_k := m(D^kE') = m(E' + 2^{−k}ℤ). The sequence g_k is non-decreasing, and g_k ≤ 1.
- **Dyadic cores.** P_k := {x : x + j2^{−k} ∈ E' for all j}. This set is σ-compact, 2^{−k}-invariant, and P_{k+1} ⊂ P_k. Put A_k := D^k(P_k), so P_k = D^{−k}(A_k), and μ_k := m(A_k) = m(P_k).
- One checks P_k ∩ (P_k + 2^{−k−1}) = P_{k+1}. Hence m(D(A_k)) = 2μ_k − μ_{k+1}, and in particular g_1 = 2μ − μ_1 (μ := μ_0).
- A_k is admissible at 2^k d. This is the lossless pull-back of `problem_b.md` §2, iterated.
- **μ_k → 0.** The sets P_k decrease to a set invariant under all dyadic rationals. Such a set is null or co-null: its Fourier coefficient at r ≠ 0 is multiplied by e(r2^{−k}) for every k, so it vanishes. Since μ ≤ 1/4, the limit is null.

## 2. Approach 1: all four shifts, Kneser, dyadic cores

Write F := E' + E' and G := D(E'). Pointwise G ⊂ F, because 2y = y + y. By Lemma 1, F ∩ (G + s) = ∅ for every s ∈ S.

**Prop. 2.1 (four shifts, PROVED).** G ∩ (G + s) = ∅ for s ∈ S. Consequently:
- m(F) + m(G + S) ≤ 1;
- m(G + S) ≥ 4g_1 − 2m(G ∩ (G+3d)) − m(G ∩ (G+4d)), by Bonferroni. Of the 6 pairs of translates, those with difference d or 2d are disjoint; the differences 3d (twice) and 4d remain.

*Remark.* At d = 1/3 the bound collapses to 2g_1, which is Theorem A, because 3d = 0. Every extremal configuration has 3d ≈ 0 (the arc with d = 1/3) or is a pull-back of one. So the extra translates never help uniformly.

**Candidate "m(G+S) ≥ 4m(E)" — FALSE.**
- Take E = {x : 6x ∈ [0, 1/6)} and d = 1/9. Then 6d ≡ −1/3, so E is admissible (lossless pull-back of the extremal arc), and m(E) = 1/6.
- G = {z : 3z ∈ [0, 1/6)} is 1/3-periodic, so G + S = G + {1/9, 2/9}, with measure 1/3 = 2m(E).
- Also m(F) = 1/3, so m(F) + m(G+S) = 2/3 < 1.
- Found by `probe.py`: N = 36, δ = 4, E = {5, 11, …, 35}.

**Prop. 2.2 (chain inequalities, PROVED).** For every k ≥ 0,

  5μ_k − 2μ_{k+1} + g_k ≤ 1.  (L_k)

For k = 0 this is Theorem A: 6μ − 2μ_1 ≤ 1.

*Proof.*
1. Let F_k := A_k + D^k(E'), a pointwise sumset. Since A_k ⊂ D^k(E'), D(A_k) ⊂ A_k + A_k ⊂ F_k.
2. **Claim:** F_k ∩ (D(A_k) + 2^k s) = ∅ for s ∈ S.
   - Suppose a' + b = 2a + 2^k s with a', a ∈ A_k and b ∈ D^kE'.
   - Lift: a' = 2^k x', a = 2^k y', b = 2^k w, with x', y' ∈ P_k and w ∈ E'.
   - Then x' + w − 2y' = s + j2^{−k} for some integer j.
   - x := x' − j2^{−k} lies in P_k ⊂ E°, by invariance. So x + w − 2y' = s with x, y', w ∈ E°, contradicting Lemma 1.
3. By step 1, D(A_k) ∩ (D(A_k) + 2^k d) = ∅. So F_k, D(A_k) + 2^k d and D(A_k) + 2^{k+1} d are pairwise disjoint, and m(F_k) + 2(2μ_k − μ_{k+1}) ≤ 1.
4. If μ_k > 0, then m(F_k) < 1. Raikov then gives m(F_k) ≥ μ_k + g_k.
5. If μ_k = 0, (L_k) reads g_k ≤ 1. ∎

This upgrades the "proof sketch only" inequality m(D^kE) + 5β_k − 2β_{k+1} ≤ 1 of `problem_b.md` §2 to PROVED. Indexing: β_k = μ_k.

**Prop. 2.3 (cross inequality M1, PROVED).** If μ_1 > 0, then μ_1 + g_2 + 2g_1 ≤ 1.

*Proof.*
1. **Claim:** (A_1 − D(G)) ∩ (2S − G) = ∅.
   - Suppose 2p − 4y = 2s − 2w with p ∈ P_1 and y, w ∈ E'.
   - Then p + w − 2y ∈ {s, s + ½}.
   - In the second case replace p by p + ½ ∈ P_1. Either way Lemma 1 is contradicted.
2. Raikov gives m(A_1 − D(G)) ≥ μ_1 + g_2, which is < 1 because the complement contains a translate of −G.
3. m(2S − G) = m(G + 2S) ≥ m((G+2d) ⊔ (G+4d)) = 2g_1, using Prop. 2.1. ∎

**Prop. 2.4 (the LP is stuck at 1/4, PROVED).**
- Maximise μ subject to: (L_0)…(L_{K−1}); M1; g_1 = 2μ − μ_1; g_k non-decreasing; μ_k non-increasing.
- Constraints with k ≥ K are dropped, so the optimum is a valid upper bound.
- The exact optimum is **1/4** for every K tested (K = 1, 2, 3, 4, 6; `lp.py`). It is attained at μ_0 = … = μ_K = 1/4, g_k = 1/4.
- The supremum stays 1/4 for the full infinite system, including μ_k → 0, but it is no longer attained.
  - Take μ_k = t(1−ε)^{k−1} for k ≥ 1 and g_k ≡ g_1 = 2μ − t.
  - (L_0) and (L_1) leave μ ≤ min((1+2t)/6, (1 − 2t(1+ε))/2), and (L_k) for k ≥ 2 is weaker than (L_1). M1 is checked the same way.
  - Letting ε → 0 and t → 1/4 drives μ → 1/4.

*Why.* A pull-back E = D^{−K}(A) has μ_0 = … = μ_K = m(A), followed by the chain of A. Its constraint at level K is just Theorem A for A. Hence every inequality of this type is consistent with an arbitrarily deep tower of pull-backs of a hypothetical A with m(A) ≈ 1/4. Such a system proves nothing beyond what it proves for "primitive" sets, and for those the base case is Theorem A itself.
- The same holds at μ = 1/5: μ_1 = 1/10, μ_k = 0 for k ≥ 2, g_1 = g_2 = 3/10 satisfies everything.
- So M1 forces G = G + ½ there, but nothing contradicts it.

**Prop. 2.5 (reduction to doubling < 3, PROVED).** Let E be admissible at d with m(E) = μ > 0.
1. Let k ≥ 0 be the first index with μ_{k+1} < μ. It exists because μ_k → 0.
2. Then E = D^{−k}(A_k) a.e., and A := A_k is admissible at 2^k d with m(A) = μ.
3. The ½-core of A has measure β' := μ_{k+1} < μ.
4. Theorem A for A, plus Raikov, give 2μ ≤ m(A+A) ≤ 1 − 2(2μ − β') < 1 − 2μ, and β' ≥ (6μ − 1)/2.
5. Hence:
   - if μ > 1/5, then m(A+A) < 1 − 2μ < 3μ;
   - if μ = 1/5, then m(A+A) < 3/5 = 3μ and β' ≥ 1/10;
   - (L_1) for A adds β' ≤ (1 − 2μ)/4 + μ_{k+2}/2. ∎

**Corollary 2.6 (PROVED).**
- Problem B on 𝕋 has no solution, provided (★) holds: **no admissible A with m(A) = 1/5 has m(A+A) < 3m(A).**
- Conjecture B′ restricted to μ > 1/5, which is the bound c = 1/5, follows from: no admissible, non-½-periodic A with m(A) > 1/5 has m(A+A) < 1 − 2m(A).

**HEURISTIC: how (★) could be attacked.**
- A continuous 3k−4 theorem on 𝕋 at density 1/5 would put A inside a Bohr set {x : nx ∈ I} with m(I) ≤ m(A+A) − m(A) < 2/5. So A would have density > 1/2 there.
- Inside n parallel short arcs, A + A − 2A should then fill a neighbourhood of radius about 1/3 of the lattice (1/n)ℤ. That would contradict admissibility, as for single arcs.
- Both steps are unproved here. To our knowledge, the first is unavailable in the literature at this density.

## 3. Approach 2: Fourier and rearrangement

- Expanding 1_E = Σ a_r e(rx) gives T_E(Δ) = Σ_r a_r² \overline{a_{2r}} e(rΔ). Equivalently, T_E(Δ) = ½⟨1_E * 1_E, h(· − Δ)⟩, where h(z) = 1_E(z/2) + 1_E(z/2 + ½) ∈ {0, 1, 2} is the doubling push-forward.
- **Rearrangement (FALSE as a route).** Riesz–Sobolev on 𝕋 (Baernstein–Taylor 1976; Friedberg–Luttinger) gives upper bounds ⟨f*g, h⟩ ≤ ⟨f**g*, h*⟩. Conjecture B′ needs: "T_E = 0 on S ⇒ m(E) small", which is a lower bound on T_E.
  - The reverse inequality T_E(Δ) ≥ T_{E*}(Δ) is false. Take E = {x : 5x ∈ [0, 1/6)} and Δ = 1/10. Then T_E(1/10) = T_{arc}(1/2) = 0, but T_{E*}(1/10) > 0, because 1/10 ∈ (−1/3, 1/3).
  - The doubling inside h also destroys the symmetric-decreasing structure: the h of an arc is not the rearrangement of the h of a general E.
- **Fourier.**
  - T_E is non-negative and continuous, so vanishing at 4 points carries no L¹ information.
  - The bound obtained from T_E(s) = 0 is μ³ ≤ max_{r≠0}|K̂(r)|/K̂(0) · sup|Ê| · μ(1−μ), with K = Σ_s c_s δ_s. This bound is ≥ μ²(1−μ), so it gives only μ ≤ 1/2.
  - A Delsarte-type LP needs T_E = 0 on neighbourhoods. The compact-core argument of Theorem B gives such neighbourhoods, but not of uniform size.

## 4. Approach 3: discrete Kneser in ℤ/N

**Prop. 4.1 (discrete Theorem A, PROVED).** Let E ⊂ ℤ/N be admissible for δ, i.e. no a + c − 2b ∈ S_δ + {−1, 0, 1}. Put F̃ := E + E + {0,1} and G̃ := 2·E + {0,1}. Then:
- G̃ ⊂ F̃, and F̃ ∩ (G̃ + s) = ∅ for s ∈ S_δ. Indeed i − j ∈ {−1, 0, 1} for i, j ∈ {0, 1}.
- Hence |F̃| + 2|G̃| ≤ N.
- **Kneser's theorem.** Let H be the stabiliser of F̃.
  - If H = ℤ/N, then |F̃| = N.
  - Otherwise 1 ∉ H, so |{0,1} + H| = 2|H|. Kneser gives |F̃| ≥ |E+H| + |E+H| + 2|H| − 2|H| ≥ 2|E|.
- With β_N := 2|E| − |G̃|, which equals |E ∩ (E + N/2)| for even N and |E ∩ (E + (N+1)/2)| for odd N, we get **6|E| ≤ N + 2β_N**.
- Checked on 2410 random admissible sets (`check_discrete_A.py`).

**For even N, induction does not close (PROVED).**
- P = E ∩ (E + N/2) is the full preimage of some A ⊂ ℤ/(N/2), and A is admissible for δ mod N/2 (lift a triple and use P = P + N/2).
- Hence α(N) ≤ (N + 4α(N/2))/6. With α(N/2) ≤ N/12 this gives only 2N/9.
- For odd N the "half period" (N+1)/2 is only approximate, so there is no sub-group to induct on.
- So the ±1 slack and integrality add nothing beyond the continuous argument. The mixed-set obstruction reappears verbatim.

## 5. Approach 4: structure of extremal and near-extremal sets (NUMERICAL, exact)

`enum_max.c` enumerates **all** admissible E ∋ 0 of a given size, for every δ. It classifies each set by its minimal period t | N and checks whether u·(E mod t) is a cyclic interval for some unit u of ℤ/t.

| Size | Range | Result |
|---|---|---|
| ⌊N/6⌋ (maximum) | 12 ≤ N ≤ 100 | **every** set is a dilated arc pull-back (0 exceptions over 89 values of N). For odd N, u = 2 occurs: the discrete form of D^{−1}(arc), e.g. {0, 1, 13, 14} ⊂ ℤ/27 |
| ⌊N/6⌋ − 1 | 12 ≤ N ≤ 60 | each set is extendable to a maximum set, or a dilated arc pull-back, or neither. The "neither" sets (e.g. {0,…,4} ∪ {28, 29, 30} ⊂ ℤ/54 with δ = 18) are **two near-antipodal arcs of unequal length**: a half-periodic core plus a half-period-free remainder, exactly the mixed regime of Prop. 2.5 |

**HEURISTIC reading.**
- The extremisers are rigid: arcs and their character pull-backs.
- The only near-extremal competitors are mixed two-arc sets, which are covered by the ≤ 4-arc LP of `problem_b.md` (sup 1/6).
- This supports a stability statement of the form "μ ≥ 1/6 − η ⇒ E is O(η)-close to a dilated arc pull-back". No proof is offered.

## Scripts (`scripts/conjecture_b_prime/`)

| File | Purpose |
|---|---|
| `lp.py` | exact rational simplex (Fractions) for the LP of Prop. 2.4 |
| `probe.py` | random greedy admissible sets; tests the candidate inequality m(G+S) ≥ 4m(E) (refuted) |
| `check_discrete_A.py` | verifies Prop. 4.1 on random admissible sets |
| `enum_max.c` | exhaustive enumeration and classification of maximum and near-maximum sets (`cc -O2 enum_max.c -o enum_max; ./enum_max Nmin Nmax [offset]`) |
| `RESULTS.txt`, `enum_K0.txt`, `enum_K1.txt` | raw outputs |

Total compute was under 2 minutes.

> **Tools.** The exact searches are now run with the multithreaded Rust ports in `search/` (`make search` → `target/release/<name>`, same arguments and output as the C program of the same name). The C files are kept as reference implementations; `make rust-search` checks the two agree bit-for-bit (`scripts/rust_port/VALIDATION.txt`).
