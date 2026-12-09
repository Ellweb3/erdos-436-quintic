# Compactness for σ₁: attainment on a limit group, and what (Z) then gives

> **Review status (independent referee, 2026-12-09): ACCEPT WITH RESERVATIONS.** Limit-group machinery re-derived;
> Lemma 1.1, Cor 1.2, Prop 1.3, Thm 2.1, Lemma 2.2, Thm 2.4 (attainment), Prop 3.1, Cor 3.3(b) CORRECT.
> Fixes: Lemma 2.3 never uses E_n — state it for any countable Γ₀ ≤ ℤ* and any t* (Thm 3.2 step 4 and Cor 3.3(b)
> need this general form); Thm 3.2 step 4 justification "(G,2d) is the limit of (E_n,2t_n)" is false as written —
> use generalised Lemma 2.3 with 2^j t*; "a.e. G[2]-invariant ⇒ S = D⁻¹(A)" needs Haar averaging over the subgroup;
> m(F_{S′}) = 3/5 needs justification. **Cor 3.3(a) badly quantified:** Γ₀ depends on the maximising sequence and 𝒰;
> correct form: "under (Z), if σ₁ = 1/5 then every maximising sequence and ultrafilter yield Γ₀ with ∩2^kΓ₀ ≠ 0".
> Prop 1.3's numerical check is tautological (exact pull-back).


Scope: does compactness turn "every admissible E has m(E) < 1/5" (Thm 4.4 of `freiman_circle.md`, under (Z)) into the strict sup σ₁ < 1/5 that `torus_d2.md` Cor. D3 needs for non-torsion twists? This is the fixed-point issue of `covering.md` §5.2.

Labels: **PROVED** (complete proof here, or a refereed lemma of this repo cited by name), **CITED**, **NUMERICAL**, **HEURISTIC**, **FALSE**. This note has **not been refereed**. Scripts are in `scripts/cov_limit/`.

Notation:
- T_f(s) := ∫∫ f(x) f(y) f(2y − x + s) dx dy on a compact abelian group G with Haar probability m.
- A measurable S ⊂ G is *admissible at d* if T_S(d) = T_S(2d) = 0.
- σ(G, d) := sup m(S) over such S. σ₁ := sup_t σ(𝕋, t).
- F_S := {1_S * 1_S > 0}, the open essential sumset.
- "Limit group": a compact, connected, metrizable abelian G, i.e. a group whose dual Γ is countable and torsion-free.

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | T_f(s) = Σ_r f̂(r)² · conj(f̂(2r)) · e(rs) for real f. Hence \|T_f − T_g\| ≤ 3‖f−g‖^∧_∞ for 0 ≤ f, g ≤ 1, where ‖h‖^∧_∞ = sup_r \|ĥ(r)\| | PROVED |
| 2 | T is **not** weak-* continuous, and neither semicontinuity holds. Pull-backs of [0, 1/6) give T ≡ 0 (or ≡ 1/72) along the sequence, but T = 1/216 for the weak-* limit | PROVED + NUMERICAL check |
| 3 | **Limit theorem.** Let (E_n, t_n) be a sequence on 𝕋 with E_n admissible at t_n. Then there are a limit group G, a point d ∈ G and f : G → [0, 1] with ∫f = lim m(E_n) and T_f(d) = T_f(2d) = 0. The point d is the limit of t_n "along the large Fourier coefficients" | PROVED |
| 4 | **Back-transfer.** Every set admissible at d on such a limit (G, d) has measure ≤ lim_𝒰 σ(𝕋, t_n). The bound holds with no ε-loss in measure, and sumsets are controlled as well | PROVED |
| 5 | **σ₁ is attained**, and so is each σ(𝕋, t): there are a limit group G, a point d and an admissible **set** S ⊂ G with m(S) = σ₁ (resp. m(S) = σ(𝕋, t) = σ(G, d)). The step from functions to sets is the support trick f ↦ {f > 0}. Attainment **on 𝕋 itself** is not proved | PROVED |
| 6 | **Margin lemma (under (Z)).** No admissible set S on a limit (G, d) has m(S) = 1/5 and m(F_S) < 3/5 | PROVED (conditional on (Z)) |
| 7 | **Reduction (under (Z)).** If σ₁ = 1/5, then every extremiser S from row 5 is a pull-back from a nontrivial group G′ = G / cl(G[2^∞]) on which x ↦ 2x is an **automorphism**. Moreover G′ = F ⊔ (2S′+d′) ⊔ (2S′+2d′) up to null sets, with m(F) = 3m(S′) = 3/5. Without this "residual" configuration, σ₁ < 1/5 | PROVED (conditional on (Z)) |
| 8 | Consequences of row 7. The residual configuration is impossible when G is a finite-dimensional torus, or more generally when Γ has no nonzero element divisible by every 2^k. Colourings: under (Z), a run-free LD(p, s) for k = 5 with non-torsion d forces a partition of such a G′ into five residual sets | PROVED (conditional on (Z)) |
| 9 | Excluding the residual configuration needs a doubling-**exactly-3** statement with tight tiling. (Z) (≤ 3k − 4) is silent there | obstruction (§4) |

**Outcome.** This is (b) together with a sharpened (c).
- Unconditionally, σ₁ is attained by a set on a compact connected group (row 5).
- Under (Z), the strict bound σ₁ < 1/5 is equivalent to excluding one explicit rigid configuration (row 7). That configuration is a 2-adic/solenoidal set of density exactly 1/5 and doubling exactly 3, which tiles G′ together with two translates of its double.
- (a) is **not** achieved.

---

## 1. Fourier form and failure of continuity

**Lemma 1.1 (PROVED).** Let f ∈ L^∞(G). Then T_f(s) = Σ_{γ∈Γ} f̂(γ)² f̂(−2γ) γ(s), and the series converges absolutely. More generally,

  T(f₁, f₂, f₃)(s) = Σ_γ f̂₁(γ) f̂₂(−2γ) f̂₃(γ) γ(s).

*Proof.*
1. Write T(f₁, f₂, f₃)(s) = ∫ f₂(y) (f₁ * f₃)(2y + s) dy.
2. The Fourier coefficients of f₁ * f₃ are f̂₁ f̂₃, which lie in ℓ¹.
3. Expand f₁ * f₃ in its Fourier series and integrate term by term against f₂(y) at the point 2y + s. This gives the formula.
4. On 𝕋, with x + w − 2y = s, this reads T_f(s) = Σ_r f̂(r)² conj(f̂(2r)) e(rs). ∎

**Corollary 1.2 (PROVED).** Each term is bounded by sup|f̂ᵢ| times the other two ℓ² norms. The map γ ↦ −2γ is injective because Γ is torsion-free (on 𝕋 this is clear), so Σ_γ |f̂₂(−2γ)|² ≤ ‖f₂‖². Cauchy–Schwarz then gives

  |T(f₁, f₂, f₃)| ≤ min_i ‖f_i‖^∧_∞ · ∏_{j≠i} ‖f_j‖₂.

So T is controlled by the U²-type norm ‖·‖^∧_∞, and |T_f − T_g| ≤ 3‖f − g‖^∧_∞ for 0 ≤ f, g ≤ 1.

**Proposition 1.3 (PROVED; NUMERICAL check `fourier_check.py`).** Let A = [0, 1/6) and f_n = 1_{φ_n^{-1}A}. Then f_n → 1/6 weak-*.
- At t_n with n t_n = 1/3: T_{f_n}(t_n) = T_A(1/3) = 0 by Lemma 1.1 of `torus_d2.md`. The limit has T_{1/6} ≡ 1/216 > 0.
- At t_n = 0: T_{f_n}(0) = T_A(0) = 1/72 > 1/216.

So T is neither upper nor lower semicontinuous under weak-* convergence. Admissibility of the weak-* limit fails. The cause is the mass of f̂_n at the frequencies r ∈ nℤ, which escapes to infinity. The fix is to follow those frequencies, not to fix them.

## 2. The limit object

Fix a non-principal ultrafilter 𝒰 on ℕ and let ℤ* = ℤ^ℕ/𝒰. For ρ = [r_n] ∈ ℤ*, all limits below are taken along 𝒰.

**Theorem 2.1 (limit theorem, PROVED).** Let E_n ⊂ 𝕋 be admissible at t_n, with m(E_n) → μ. Then there are a limit group G, a point d ∈ G and a measurable f : G → [0, 1] with ∫f = μ and T_f(d) = T_f(2d) = 0.

*Proof.* Write f_n = 1_{E_n} and set c(ρ) := lim f̂_n(r_n) for ρ = [r_n].
1. **c is well defined and square-summable.** For distinct ρ₁, …, ρ_K, the representatives r_{j,n} are distinct for 𝒰-most n. Bessel's inequality then gives Σ_j |c(ρ_j)|² ≤ μ. Hence supp c is countable.
2. **The group.** Let Γ₀ := ⟨supp c⟩ ≤ ℤ*. It is countable and torsion-free. Put G := Hom(Γ₀, 𝕋) and d(ρ) := st(ρ·t*) with t* = [t_n]. This is a homomorphism, so d ∈ G.
3. **The function.** Let f ∈ L²(G) have f̂ = c on Γ₀ (Riesz–Fischer).
   - Let P = Σ a_ρ χ_ρ be a real trigonometric polynomial with P ≥ 0 on G.
   - Choose a basis λ₁, …, λ_D = [ℓ_{i,n}] of the free group spanned by the ρ in its support. Write ρ = Σ k_{ρ,i} λ_i. Then for 𝒰-most n, r_{ρ,n} = Σ k_{ρ,i} ℓ_{i,n}, by Łoś applied to finitely many relations.
   - Hence P_n(x) := Σ a_ρ e(r_{ρ,n} x) equals Q(ℓ_{1,n}x, …, ℓ_{D,n}x), where Q is the polynomial P read on 𝕋^D. Since Hom(Γ₀, 𝕋) → Hom(⟨λ⟩, 𝕋) is onto (𝕋 is divisible), Q ≥ 0, so P_n ≥ 0.
   - Therefore 0 ≤ ∫ f_n P_n ≤ ∫ P_n = a₀. Letting n → ∞ along 𝒰 gives 0 ≤ ∫ fP ≤ ∫ P.
   - Positive trigonometric polynomials are uniformly dense among nonnegative continuous functions, so 0 ≤ f ≤ 1. Also ∫f = c(0) = μ.
4. **T_f(d) = 0.** Fix ε > 0 with |c(ρ)| ≠ ε for every ρ. Let R_n := {r : |f̂_n(r)| > ε}, so |R_n| ≤ ε⁻².
   - By Lemma 1.1, T_{f_n}(t_n) = Σ_{r∈R_n, 2r∈R_n} f̂_n(r)² conj(f̂_n(2r)) e(r t_n) + O(2εμ). The terms with r ∉ R_n contribute ≤ ε Σ|f̂(r)||f̂(2r)|, and those with 2r ∉ R_n contribute ≤ ε Σ|f̂(r)|².
   - The internal set [R_n] has standard size and equals {ρ : |c(ρ)| > ε}. Take the 𝒰-limit, and use T_{f_n}(t_n) = 0:

       |Σ_{|c(ρ)|,|c(2ρ)|>ε} c(ρ)² conj(c(2ρ)) e(d(ρ))| ≤ 2εμ.

   - Let ε → 0. By dominated convergence and Corollary 1.2, the full series, which is T_f(d), vanishes.
   - The same argument with 2t_n gives T_f(2d) = 0. ∎

*Example.* For the pull-backs of Prop. 1.3: Γ₀ = ⟨[n]⟩ ≅ ℤ, G = 𝕋, f = 1_{[0,1/6)} and d = 1/3. The limit recovers the arc, not the constant.

**Lemma 2.2 (pointwise Lemma 1 on a limit group, PROVED).** Write Γ₀ = ∪_k Λ_k with Λ_k free of rank D_k and increasing. Let π_k : G → 𝕋^{D_k} be restriction to Λ_k. Let S° be the set of x ∈ S such that:
- E(1_S | π_k)(x) → 1 (martingale convergence; this holds a.e. on S);
- for every k, π_k x is a Lebesgue point of g_k, where E(1_S | π_k) = g_k ∘ π_k.

Then m(S° Δ S) = 0, T_S(d) = 0 ⇔ there is no triple of S° at d, and S° + S° ⊂ F_S.

*Proof of "triple ⇒ T > 0".* Let x + w − 2y = d with x, y, w ∈ S°.
1. Pick k with g_k > 0.9 at π_k x, π_k y and π_k w.
2. Let V = π_k⁻¹(B_r) and V′ = π_k⁻¹(B_{r′}), with r′ ≪ r/D_k, and choose r small enough that S fills > 0.8 of x+V, of y+V′ and of w + π_k⁻¹(B_{r+2r′}).
3. Take x′ uniform on x+V and y′ uniform on y+V′. Then w′ = 2y′ − x′ + d has density ≤ 1/m(V) on w + π_k⁻¹(B_{r+2r′}).
4. So P(w′ ∉ S) ≤ 0.2 (1 + 2r′/r)^{D_k} < 1/3. With P(x′ ∉ S), P(y′ ∉ S) ≤ 0.2, all three points lie in S with positive probability, so T_S(d) > 0.

*The converse* is the argument of `problem_b.md` Lemma 1, with these neighbourhoods in place of balls. *The sumset inclusion* is the same argument with two points. ∎

**Lemma 2.3 (back-transfer, PROVED).** Let (G, d) come from Theorem 2.1 and let S ⊂ G be admissible at d. For every ε > 0 and 𝒰-most n there is an open U_n ⊂ 𝕋 with:
- U_n admissible at t_n;
- m(U_n) ≥ m(S) − ε;
- m(U_n + U_n) ≤ m(F_S) + ε.

In particular m(S) ≤ lim_𝒰 σ(𝕋, t_n).

*Proof.*
1. **Compact core.** Choose a compact K ⊂ S° with m(K) > m(S) − ε. By Lemma 2.2, Σ := K + K − 2K misses d and 2d.
2. **Cylinder.** The cylinders π_k⁻¹π_k(·) decrease to the original compact set, so for large k, B := π_k K satisfies:
   - B + B − 2B misses π_k d and 2π_k d with a margin 6η;
   - m(B + B) ≤ m(K + K) + ε ≤ m(F_S) + ε.
3. **Pull back to the circle.** Let B′ be the open η-neighbourhood of B and ι_n(x) := (ℓ_{1,n}x, …, ℓ_{D,n}x), a homomorphism 𝕋 → 𝕋^D. Set U_n := ι_n⁻¹(B′).
   - ι_n(t_n) → π_k d along 𝒰, so U_n has no triple at t_n or 2t_n, and is therefore admissible.
   - (ι_n)_* m → Haar along 𝒰, by Weyl: Σ k_i ℓ_{i,n} ≠ 0 for 𝒰-most n whenever k ≠ 0. Portmanteau then gives liminf m(U_n) ≥ m(B′) ≥ m(K), and limsup m(U_n + U_n) ≤ m(cl(B′ + B′)) ≤ m(B + B) + o_η(1). ∎

**Theorem 2.4 (attainment, PROVED).**
- **(i)** σ₁ = max over limit pairs (G, d) of σ(G, d), and the maximum is attained by a set: there are G, d and S admissible at d with m(S) = σ₁.
- **(ii)** For each t ∈ 𝕋 there are G_t, d_t and S with m(S) = σ(𝕋, t) = σ(G_t, d_t).

*Proof.*
1. Take E_n with m(E_n) → σ₁ (for (ii): with t_n ≡ t), and let f be the function of Theorem 2.1.
2. Put S := {f > 0}. The integrand f(x)f(y)f(w) vanishes a.e. and is positive exactly where 1_S(x)1_S(y)1_S(w) is. Hence T_S(d) = T_S(2d) = 0.
3. So σ₁ = ∫f ≤ m(S) ≤ σ₁, the last step by Lemma 2.3. Hence f = 1_S a.e. ∎

*Remarks.*
- The support trick removes any need to extend Thm 4.4 from sets to functions.
- Whether G can be taken to be 𝕋 is **open**. Genuine 𝕋^D limits arise, e.g. from pull-backs by x ↦ (nx, n²x), and so do solenoids, from Γ₀ ∋ [2^{K_n}] with K_n → ∞.

## 3. Strictness under (Z)

**Proposition 3.1 (margin lemma, PROVED under (Z)).** Let (G, d) be a limit pair and S ⊂ G admissible at d, with m(S) = μ ∈ [1/5, μ*] and m(F_S) ≤ 3μ − c for some c > 0. Then (Z) fails.

*Proof.*
1. **Circle set.** Lemma 2.3 gives circle sets U_n admissible at t_n, with m ≥ μ − ε and m(U_n + U_n) ≤ 3μ − c + ε.
2. **Discretise.** Take a compact core and cells as in Lemma 4.1 of `freiman_circle.md`. This gives J ⊂ ℤ/p admissible at δ, with |J| ≥ (μ − 2ε)p and |2J| ≤ (3μ − c/2)p ≤ 3|J| − 4.
3. **Check (Z)'s hypotheses.** |J| lies in the range of (Z). The density condition 2|2J| − 2|J| ≤ p − 4 holds because 2(3μ − c/2) − 2μ = 4μ − c < 1 for μ ≤ μ* < 1/4 (as in Thm 4.4 step 3).
4. **Contradiction.** Lemma 3.1 of `freiman_circle.md` gives 6|J| ≤ p + 3, which contradicts μ > 1/6. ∎

**Theorem 3.2 (reduction, PROVED under (Z)).** Assume (Z) and σ₁ = 1/5. (By `covering.md`, (Z) already gives σ₁ ≤ 1/5.) Let S be an extremiser from Thm 2.4(i), on a limit pair (G, d). Then:
- S is invariant under N := cl(∪_k G[2^k]), so S = π⁻¹(S′) with π : G → G′ := G/N;
- G′ ≠ 0, its dual is Γ′ = ∩_k 2^k Γ₀ (uniquely 2-divisible), and x ↦ 2x is an automorphism α of G′;
- S′ is admissible at d′ = π(d), with m(S′) = 1/5 and m(F_{S′}) = 3/5;
- G′ = F_{S′} ⊔ (αS′ + d′) ⊔ (αS′ + 2d′) up to null sets.

*Proof.*
1. **Three disjoint sets.** For compact K ⊂ S°, the sets K+K, 2K+d and 2K+2d are pairwise disjoint pointwise (Lemma 2.2). Also m(2K) = m(K + G[2]).
2. **The inequality.** Exhausting S° by compacts K gives m(F_S) ≤ 1 − 2 lim m(K + G[2]).
3. **Invariance under G[2].** If S is not G[2]-invariant, then m(S ∪ (S+h)) > 1/5 for some h ∈ G[2], so m(F_S) < 3/5. This contradicts Prop. 3.1. So S = D⁻¹(A) with A := D(S).
4. **Descent.** By Lemma 1.1 of `torus_d2.md` (for D : G → G), A is admissible at 2d. It is an extremiser, and m(F_A) = m(F_S), because 1_S*1_S = (1_A*1_A)∘D. The pair (G, 2d) is the limit of (E_n, 2t_n), so Lemma 2.3 and Prop. 3.1 apply to A as well.
5. **Induction.** Repeating, S is invariant under G[2^k] for every k, and hence under N, since the set of invariance translations is closed.
6. **The quotient.** The annihilator of N is ∩ 2^kΓ₀, and that group is uniquely 2-divisible. If it were 0, then S would be null or conull.
7. **Tight tiling.** On G′ we have G′[2] = 0, so the inequality of step 2 is an equality and the three sets tile G′. ∎

**Corollary 3.3 (PROVED under (Z)).**
- **(a)** If Γ₀ has no nonzero element divisible by every 2^k, then σ₁ < 1/5. For example, the extremiser cannot live on a finite-dimensional torus.
- **(b)** *Colourings.* Apply Thm 2.1 to five disjoint t_n-admissible sets of total measure → 1, with a common 𝒰 and a common Γ₀. Then Σ f_j = 1, and Σ m({f_j > 0}) ≥ 1 with each term ≤ 1/5. So each support is a residual extremiser of Thm 3.2, and they partition the **same** G′. So the non-torsion case of `torus_d2.md` Cor. D3 is reduced to excluding five residual sets that partition G′.

## 4. The obstruction

- In the residual case every inequality is tight: m(2S′) = m(S′) and m(F) = 3m(S′). (Z) needs |2J| ≤ 3|J| − 4. Discretising the residual set gives only |2J| ≈ 3|J| + O(εp). No ℤ/p or 𝕋 theorem gives structure at doubling exactly 3: two generic arcs already have doubling 3.
- What is left is the extra information that F, αS′ + d′ and αS′ + 2d′ **tile** G′. Turning that tiling into a contradiction (for instance via the second family 2S′ − S′, S′ − d′, S′ − 2d′, also tight at 3/5) is **open**.
- In circle terms (HEURISTIC), residual limits come from near-extremisers whose iterated ½-cores stay of measure ≈ 1/5 to depth k_n → ∞. This is exactly the fixed point of `covering.md` §5.2, now isolated as one exact object.

## 5. Numerics

`scripts/cov_limit/fourier_check.py` (pure Python), output in `RESULTS_fourier_check.txt`:
- the identity of Lemma 1.1 holds on ℤ/97 to 3·10⁻¹⁶;
- T_A(1/3) = 0 and T_A(0) = 1/72 for A = [0, 1/6);
- the pull-backs for n = 2, 3, 5 reproduce these values, while the weak-* limit has T = 1/216.

The Rust search was not used. The background job was not touched.
