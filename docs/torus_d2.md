# Problem B₂ on 𝕋^D (D ≥ 2): dimension reduction to the circle

> **Review status (independent referee, 2026-12-09): ACCEPT WITH RESERVATIONS.** All proofs re-derived; no error changes a result.
> Lemma 1.1 (pull-back), Lemma 2.1 (slicing; works for every z, L may be disconnected/finite, Weil's formula, no direct-factor
> assumption), Theorem D′ (the integrand of T_{K₀}(d′) is identically 0 for torsion d′ near d — no continuity of T used, same
> mechanism as Theorem B of problem_b.md) and the bound 0.23857 on every torus 𝕋^D: CORRECT.
> Corrections: (i) Theorem D: t = g/n depends on the representative (e.g. (1/5,2/5) = (6,2)/5); consistent because
> σ(𝕋,t) ≥ σ(𝕋,kt), so σ(𝕋,t) depends only on the order of t — state this. (ii) §7.1 "reach 1/5 only if D=1 can" holds for
> torsion d only; for non-torsion d it gives only σ₁ ≥ 1/5. (iii) Conditional exclusion under (Z) holds when some d_u is torsion;
> general d needs sup < 1/5. (iv) Finite-K remark: fix v and use the event {v_p(a)=v}. (v) §6.4: a class is a coset of
> 5ℤ/N₁ × ℤ/N₂ in general; cleaner: the measurable version pulls back an arc of length 1/5, which is never admissible.
> (vi) Write σ, not α_D (clash with grid α_D(N)). (vii) The slice check is a code sanity check, tautological given Lemma 2.1.
> Scope: tori 𝕋^D only (not 𝕋^D × G, solenoids).


Scope: the two-twist Problem B₂ of `ld_families.md` §2 on K = 𝕋^D, D ≥ 2. Can a higher-dimensional torus give a run-free LD process for k = 5, i.e. a negative answer to Question `q:model` of `paper/erdos436.tex`?

Labels:
- **PROVED**: complete proof here. Lemma 1, Theorem A and Theorem B of `problem_b.md`, and Thm 4.2 and 4.4 of `freiman_circle.md`, are cited by name.
- **NUMERICAL**: exact SAT computation. Scripts are in `scripts/torus_d2/`, raw output in `RESULTS_*.txt` there.
- **HEURISTIC / FALSE**: as stated.

(Refereed — see Review status above.).

**Notation.**
- E ⊂ K is measurable, and E° is the set of its Lebesgue density points that lie in E.
- E is *admissible at d* if T_E(d) = T_E(2d) = 0, where T_E(Δ) = ∫∫ 1_E(x)1_E(y)1_E(2y − x + Δ) dx dy.
- By Lemma 1 of `problem_b.md` (valid on 𝕋^D), E is admissible at d ⇔ there are no x, y, w ∈ E° with x + w − 2y ∈ {d, 2d}.
- σ(K, d) := sup{ m(E) : E ⊂ K admissible at d }, and σ₁ := sup_{t∈𝕋} σ(𝕋, t).
- Known: σ₁ ≤ μ* = 0.23857 (`freiman_circle.md` Thm 4.2). Conjecturally σ₁ = 1/6.
- For a primitive v ∈ ℤ^D, L_v := {sv mod ℤ^D : s ∈ ℝ}. This is a closed one-dimensional subtorus, and s ↦ sv identifies it with 𝕋.

---

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | **Pull-back identity.** T_{φ⁻¹A}(d) = T_A(φ(d)) for every continuous surjective homomorphism φ : 𝕋^D → 𝕋^{D′}. Hence σ(𝕋^D, d) ≥ σ(𝕋^{D′}, φ(d)) | PROVED |
| 2 | **Slicing.** If d lies in a closed subgroup L ≤ K, then σ(K, d) ≤ σ(L, d). This holds even though triples x, y, w with x + w − 2y ∈ L need not lie in one coset of L: the coset-internal triples alone give the bound | PROVED |
| 3 | **Theorem D (torsion d).** Every torsion d ≠ 0 lies on a circle L_v: write d = (g/n)v with v primitive. Then σ(𝕋^D, d) = σ(𝕋, g/n). More precisely, for a.e. z the slice of E along z + L_v is admissible at g/n in 𝕋 | PROVED |
| 4 | **Theorem D′ (all d).** For every D and every d ∈ 𝕋^D, σ(𝕋^D, d) ≤ σ₁. So sup_d σ(𝕋^D, d) = σ₁ for every D. In particular **every class of every run-free LD(p, s) colouring of every torus has m ≤ 0.23857** (was 1/4) | PROVED |
| 5 | The 2-torsion gives nothing new. If 2d = 0, only null sets are admissible. Half-coordinate twists are circle twists in disguise: (1/2, 1/6) ↦ 1/6 on L_(3,1); (1/3, 1/2) ↦ 1/6 on L_(2,3); (1/2, 1/3) ↦ 1/6 on L_(3,2) | PROVED |
| 6 | **Colourings.** A 5-colouring of 𝕋^D with every class admissible at a torsion d = (g/n)v restricts, on a.e. line z + L_v, to a partition of 𝕋 into five sets admissible at t = g/n. One of them has measure ≥ 1/5. For non-torsion d, the same holds up to ε: five disjoint t′-admissible sets of total measure ≥ 1 − ε | PROVED |
| 7 | Consequence: **conditionally on (Z)** (the hypothesis of `freiman_circle.md` Thm 4.4), no LD(p, s) family on any torus 𝕋^D is run-free for k = 5 when some d_u is torsion. For non-torsion d this needs the slightly stronger "σ₁ < 1/5", or at least that five disjoint t-admissible sets of 𝕋 cannot have total measure arbitrarily close to 1. That follows from Conjecture B′ (two-twist form) but has not been derived from (Z) | PROVED (conditional) |
| 8 | SAT (CaDiCaL) on cells with slack {−1,0,1}²: no admissible set of more than cells/6 cells, for every shift of 12×12, 14×14, 16×16, 12×18, 18×18 and 10×30 (up to 324 cells; 18×18 had timed out before with B&B). Checked against `ld_families/alpha` on 8 grids with 0 mismatches | NUMERICAL (exact) |
| 9 | 2000 random slices of maximal 2-D witnesses (10 shifts, including half-coordinate ones) are all 1-D admissible at t, as Theorem D predicts | NUMERICAL (sanity check) |
| 10 | Exact-grid (no slack) 5-colourings of ℤ/N₁ × ℤ/N₂ **exist** for many shifts, e.g. colour = first coordinate mod 5. They are colourings of a **finite** group. They do not survive to measurable sets on a torus, and an LD process on a finite K violates axiom (U). With slack, every grid tested is UNSAT | NUMERICAL (exact); remark PROVED |

**Bottom line.**
- Higher dimension gives **no extra room** for the single-class problem: α_D = α₁ as suprema, for every D. The 2-torsion of 𝕋^D and half-coordinate twists are no help.
- For colourings, D ≥ 2 reduces exactly to an (unbalanced) five-set partition of the circle when d is torsion. For non-torsion d it reduces to the circle up to an ε-loss.
- So a 2-D LD barrier for k = 5 is **not plausible beyond the 1-D one**. The whole torus programme now rests on Conjecture B′ on 𝕋 (two twists, sup form).
- What is not proved: an unconditional exclusion. Unconditionally we only have σ₁ ≤ 0.2386 > 1/5, so 5·σ₁ > 1 does not rule out five classes.

---

## 1. Pull-back (PROVED)

**Lemma 1.1.** Let φ : 𝕋^D → 𝕋^{D′} be a continuous surjective homomorphism, A ⊂ 𝕋^{D′} measurable, and E = φ⁻¹(A). Then T_E(Δ) = T_A(φ(Δ)) for every Δ.

*Proof.* The integrand is 1_A(φx) 1_A(φy) 1_A(2φy − φx + φΔ). The pushforward of Haar measure on (𝕋^D)² under φ × φ is Haar measure on (𝕋^{D′})², because φ is surjective. ∎

So E is admissible at d iff A is admissible at φ(d), and m(E) = m(A). This makes the "lossless pull-back" of `problem_b.md` §2 an identity, with no density-point bookkeeping.

## 2. Slicing (PROVED)

**Lemma 2.1.** Let L ≤ K be a closed subgroup with d ∈ L, and let m_L be the Haar probability measure on L. Then σ(K, d) ≤ σ(L, d).

*Proof.*
1. Fix E admissible at d. Replacing E by a Borel subset of full measure, E° is Borel.
2. By Lemma 1, E° contains no x, y, w with x + w − 2y ∈ {d, 2d}. This is a **pointwise** statement, so it applies to every triple, whatever cosets the points lie in.
3. For z ∈ K put S_z := {ℓ ∈ L : z + ℓ ∈ E°}, a Borel subset of L.
4. If ℓ₁, ℓ₂, ℓ₃ ∈ S_z, then (z+ℓ₁) + (z+ℓ₃) − 2(z+ℓ₂) = ℓ₁ + ℓ₃ − 2ℓ₂. By step 2 this is not in {d, 2d}.
5. So S_z has no triple at d or 2d at all, and the integrand of T^L_{S_z}(d), T^L_{S_z}(2d) vanishes identically. Hence S_z is admissible in L and m_L(S_z) ≤ σ(L, d).
6. By Fubini on K → K/L (Weil's formula), m(E) = m(E°) = ∫_{K/L} m_L(S_z) dz̄ ≤ σ(L, d). ∎

*Remark (why the brief's worry does not bite).* Triples with x + w − 2y = d can indeed straddle three different cosets of L. Those constraints are simply discarded. The coset-internal ones already give the upper bound. The loss is in the other direction: σ(L, d) can be much larger than σ(K, d), e.g. for finite L.

## 3. Theorem D: torsion twists (PROVED)

**Theorem D.** Let d ∈ 𝕋^D be torsion with 2d ≠ 0. Write d = u/n with u ∈ ℤ^D, g = gcd(u), v = u/g, so v is primitive and d = (g/n)v ∈ L_v. Then:
- σ(𝕋^D, d) = σ(𝕋, g/n);
- for every E admissible at d and a.e. z, the set {s ∈ 𝕋 : z + sv ∈ E°} is admissible at g/n in 𝕋.

*Proof.*
- A primitive v extends to a basis of ℤ^D. So some M ∈ GL_D(ℤ) has first column v, and the automorphism x ↦ Mx of 𝕋^D maps 𝕋 × 0 onto L_v and M⁻¹d to (g/n, 0, …, 0).
- Automorphisms preserve Haar measure and the triple condition, so we may assume v = e₁ and d = (g/n, 0, …, 0).
- (≤, and the slice statement) Apply Lemma 2.1 with L = 𝕋 × 0.
- (≥) Apply Lemma 1.1 with φ the first-coordinate projection and A ⊂ 𝕋 admissible at g/n. ∎

**Corollary D1 (2-torsion).**
- If 2d = 0, then x = y = w gives 2d = x + w − 2y for every x ∈ E°, so E is null. Examples are d = (½, 0) and d = (½, ½); the grid search confirms α = 0 there.
- Otherwise, a half-coordinate gives nothing new. For instance:

| d ∈ 𝕋² | u/n | v | t = g/n |
|---|---|---|---|
| (½, 1/6) | (3,1)/6 | (3,1) | 1/6 |
| (1/3, ½) | (2,3)/6 | (2,3) | 1/6 |
| (½, 1/3) | (3,2)/6 | (3,2) | 1/6 |
| (¼, 1/3) | (3,4)/12 | (3,4) | 1/12 |
| (½, a/N) | (N, 2a)/2N | (N, 2a)/g | g/2N |

  Each has σ(𝕋², d) = σ(𝕋, t). For t = 1/6 and t = 1/12, σ ≥ 1/6 is attained by 2-fold and 4-fold pull-backs of the arc [0, 1/6) (d = 1/3).

## 4. Theorem D′: every twist (PROVED)

**Theorem D′.** For every D and d ∈ 𝕋^D, σ(𝕋^D, d) ≤ σ₁. Consequently sup_d σ(𝕋^D, d) = σ₁, and σ(𝕋^D, d) ≤ μ* = 0.23857 by `freiman_circle.md` Thm 4.2.

*Proof.*
1. Let E be admissible at d and ε > 0.
2. Choose a compact K₀ ⊂ E° with m(K₀) > m(E) − ε. By Lemma 1, Σ := K₀ + K₀ − 2K₀ is compact and misses {d, 2d}. Let 3η := dist(Σ, {d, 2d}) > 0.
3. Torsion points are dense, so pick a torsion d′ with |d′ − d| < η. Then dist(Σ, d′) > 2η and dist(Σ, 2d′) > η, so K₀ has no triple at d′ or 2d′. Hence K₀ is admissible at d′.
4. Also 2d′ ≠ 0, since 2d′ ∉ Σ ∋ 0.
5. By Theorem D, m(K₀) ≤ σ(𝕋, t′) ≤ σ₁. Let ε → 0.
6. Equality of the supremum follows from Lemma 1.1, using the projection to a coordinate. ∎

**Which d are genuinely higher-dimensional?** If the closure H of ⟨d⟩ lies in some circle L_v, then σ(𝕋^D, d) = σ(𝕋, t) exactly, by Lemma 2.1 plus Lemma 1.1. This covers every torsion d and every d with H a one-dimensional subtorus, e.g. (α, 2α).
- Otherwise only the bound ≤ σ₁ of Theorem D′ holds. This happens when dim H ≥ 2, or when dim H = 1 and H is disconnected, e.g. d = (α, ½) with α irrational.
- For d = (α, ½), pull-backs by characters k₁x₁ + k₂x₂ give twists k₁α + k₂/2, which are dense. So σ(𝕋², (α, ½)) ≥ sup_t σ(𝕋, t) over a dense set, which is ≥ 1/6, since arcs give σ(𝕋, t) ≥ min(t, 1 − 2t)/2 for t ∈ (0, ½), and this tends to 1/6 as t → 1/3.
- The four-twist set {±d, ±2d} of LD(3,1) also lies in L_v, so everything above holds verbatim for it.

## 5. Colourings (PROVED)

**Corollary D2.** Let c be a 5-colouring of 𝕋^D whose classes E₁, …, E₅ are all admissible at d.
- (a) *d torsion, d = (g/n)v.* For a.e. z the slices S_{j,z} = {s : z + sv ∈ E_j°} are pairwise disjoint, cover 𝕋 up to a null set, and are each admissible at t = g/n. So the circle carries a partition into five t-admissible sets ("unbalanced Problem B₂ on 𝕋"), and one class has m ≥ 1/5.
- (b) *d arbitrary.* For every ε there are a torsion d′ and five disjoint t′-admissible subsets of 𝕋 with total measure ≥ 1 − ε. Apply step 3 of Theorem D′ to compact cores K_j ⊂ E_j° (finitely many η's), then slice as in (a).

**Corollary D3 (conditional).** Assume (Z) of `freiman_circle.md` Thm 4.4, so every admissible A ⊂ 𝕋 has m(A) < 1/5.
- Then no LD(p, s) family (p odd, any s, any C, any torus 𝕋^D) is run-free for k = 5 if some d_u = C(2u) − C(u) is torsion. This uses only the pair {d_u, 2d_u} (`ld_families.md` Thm 1) and D2(a).
- If every d_u is non-torsion, D2(b) needs five disjoint t-admissible sets with m(A_j) ∈ (1/5 − ε, 1/5) for every ε. That excludes them as soon as σ₁ < 1/5. It is **not shown** that (Z) as stated gives the strict supremum: the proof of Thm 4.4 needs μ ≥ 1/5 in its step 1.

**Remark (finite K, PROVED).** Exact-grid solutions are colourings of a finite group G = ℤ/N₁ × ℤ/N₂ (or ℤ/5). Taking K = G in the LD process X_n = c(θ + nα + C(uℓ(a+n))) breaks (U), for every c.
- Fix a ≠ 0 with v = v_p(a), and take r = |G|·p^{v+s}.
- Then rα = 0 and ℓ(a+r) ≡ ℓ(a) (mod p^s), so X_r = X₀ identically, and (X₀, X_r) is not uniform on (ℤ/5)².

On a torus the cell discretisation forces the {−1, 0, 1}^D slack (`problem_b.md` Thm B). That is why exact-grid solutions say nothing about measurable colourings.

## 6. Numerics

**6.1 Validation (`validate.py`, `RESULTS_validate.txt`).** `gridsat.py` builds the CNF:
- one clause ¬a ∨ ¬b ∨ ¬c per triple with a − 2b + c ∈ τ + S, for τ ∈ {δ, 2δ} (optionally ±);
- cell 0 ∈ A, by translation invariance;
- |A| ≥ k as a sequential counter, solved by CaDiCaL 1.5.3 (python-sat).

Every SAT witness is re-checked by a direct triple test. The exact α for every shift of 5×5, 6×6, 4×9, 6×8, 8×8, 6×10, 9×9 and 7×10 agrees with the refereed branch-and-bound `ld_families/alpha`: 0 mismatches.

**6.2 Single class with slack, above cells/6 (`above.py`, `RESULTS_above_slack.txt`).** For every shift δ with 0 ≤ δ_i ≤ N_i/2 (the rest follow by coordinate reflections), the test is whether |A| ≥ ⌊cells/6⌋ + 1 is SAT:

| grid | cells | shifts | \|A\| ≥ ⌊cells/6⌋+1 | wall |
|---|---|---|---|---|
| 12×12 | 144 | 48 | UNSAT for all | 2 s |
| 14×14 | 196 | 63 | UNSAT for all | 5 s |
| 16×16 | 256 | 80 | UNSAT for all | 27 s |
| 12×18 | 216 | 69 | UNSAT for all | 10 s |
| 18×18 | 324 | 99 | UNSAT for all | 593 s |
| 10×30 | 300 | 95 | UNSAT for all | 289 s |

- 18×18 had timed out with the earlier branch-and-bound (`problem_b.md`), and that was with four twists.
- 12×24, 20×20 and 18×24 were **stopped for the time budget, with no result**.
- The per-call time limit did not work, because CaDiCaL in python-sat does not support interrupts. The tracebacks in the raw file come from that and from the final `pkill`. Every listed run finished, with no TIMEOUT.

By Theorem D these are consistency checks of the circle bound, not independent evidence.

**6.3 Exact maxima and slices (`slicecheck.py`, `RESULTS_slicecheck.txt`).** On 12×12, α = 24 = cells/6, attained at shifts (0,2), (6,2), (6,4), (4,6), (3,4), and so on.
- For 10 maximal witnesses (including d = (½, 1/6), (½, 1/3), (1/3, ½), (¼, 1/3)), 200 random slices z + sv each were computed exactly in rational arithmetic, as unions of open intervals.
- All 2000 slices are admissible at t, and no slice has measure > 1/6. This matches Theorem D.

**6.4 Balanced 5-colourings (`colour5.py`, `RESULTS_colour5.txt`).** Grids 5×6, 10×6, 15×6, 10×10, 10×12, 15×12 and 20×6, every shift in the quarter, two and four twists:

| grid | no slack, 2 twists | no slack, 4 twists | slack, 2 twists | slack, 4 twists |
|---|---|---|---|---|
| 5×6 | SAT 10/11 (α=10) | SAT 10/11 | UNSAT 11/11 (α=5) | UNSAT |
| 10×6 | SAT 20/23 (α=20) | SAT 20/23 | UNSAT 23/23 (α=10) | UNSAT |
| 15×6 | SAT 30/31 (α=30) | SAT 30/31 | UNSAT 31/31 (α=15) | UNSAT |
| 10×10 | SAT 32/35 (α=20) | SAT 32/35 | UNSAT 35/35 (α=10) | UNSAT |
| 10×12 | SAT 38/41 (α=40) | SAT 36/41 | UNSAT 41/41 (α=20) | UNSAT |
| 15×12 | stopped (time) | not run | UNSAT 55/55 (α=30) | UNSAT 55/55 (α=30) |
| 20×6 | not run | not run | UNSAT 43/43 (α=20) | UNSAT 43/43 |

Here α is the largest single admissible class over all shifts. With slack, α ≤ cells/6 < cells/5 in every case, so UNSAT is already forced by the single-class bound.

- **Slack-free SAT solutions are finite-group artefacts.** Most are c(a) = a₁ mod 5 with δ₁ ≢ 0 (mod 5): each class is a coset of 0 × ℤ/N₂, so a − 2b + c has first coordinate 0, while δ, 2δ do not.
- Their measurable versions (stripes of width 1/N₁) violate the slack condition, since a − 2b + c = (0, ·) lies within δ + {−1,0,1}² whenever δ₁ ≡ ±1. In any case they live on a finite K (see the Remark in §5).
- No Monte Carlo of the LD process was run, because no slack (measurable) candidate exists.

## 7. Answer to the brief

1. **α_D vs α₁.** Equal as suprema for every D (Theorem D′). For torsion d exactly, σ(𝕋^D, d) = σ(𝕋, g/n) (Theorem D). D = 2 can exceed 1/6 only if D = 1 can, and can reach 1/5 only if D = 1 can.
2. **2-torsion.** 2d = 0 is impossible. Every torsion twist, half-coordinates included, is a circle twist on L_v. Non-torsion twists are limits of torsion ones (proof of D′).
3. **Colouring search.** UNSAT for every slack instance tested. Slack-free SAT instances exist but are finite-group artefacts.
4. **Plausibility of a 2-D barrier.** Not plausible as anything beyond the 1-D question. Any torus barrier at k = 5 yields, on almost every line, a partition of 𝕋 into five t-admissible sets (exactly for torsion d, up to ε otherwise).
   - **Proved:** σ_D ≤ 0.23857 on every torus, and the reduction D2.
   - **Conditional:** under (Z), no barrier with torsion d. Under σ₁ < 1/5 (e.g. Conjecture B′, two-twist form), no barrier at all.
   - **Not proved:** any unconditional exclusion.

## Scripts (`scripts/torus_d2/`)

| file | purpose |
|---|---|
| `gridsat.py` | SAT for exact α (single class) or a balanced 5-colouring; options `--noslack`, `--four` |
| `gridsat_lib.py` | shared encoder (with time limits); `above.py` (> cells/6 test, parallel); `colour5.py` |
| `validate.py` | cross-check against `../ld_families/alpha` |
| `slicecheck.py` | exact 1-D slices of 2-D witnesses (Theorem D sanity check) |
| `run_all.sh` | reproduces the RESULTS files (needs python-sat; a venv was used) |
