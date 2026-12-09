# Conditional theorem: no hidden rotation ⇒ runs

Setting: k ≥ 2, f : ℕ → Z/k completely additive, g = e(f/k), so g is completely multiplicative with values in μ_k.
- A *logarithmic Furstenberg system* of g is (X, μ, T). Here X = μ_k^ℤ, T is the shift, and μ is a weak* limit point, along some N_j → ∞, of the measures E^{log}_{n≤N_j} δ_{(g(n+h))_h}.
- F₀(x) = x(0).
- By construction, ∫ Φ dμ = lim_j E^{log}_{n≤N_j} Φ((g(n+h))_h) for every continuous Φ that depends on finitely many coordinates.

**Observation.** This combines FLR Theorem 2.4 with Furstenberg multiple recurrence. An expert may consider it folklore, but we have not found it stated explicitly.

**Theorem.** If g has a logarithmic Furstenberg system with trivial rational spectrum, i.e. Spec(X, μ, T) ∩ ℚ = {0}, then n with g(n) = g(n+1) = g(n+2) = 1 have positive upper logarithmic density. In particular f has three consecutive zeros.

So for Erdős #436 a counterexample g, if it exists, must have nontrivial rational spectrum in **every** logarithmic Furstenberg system. This holds for every k, odd or even, and is consistent with the periodic counterexamples for even k, which are procyclic.

## Proof

Let A = {x ∈ X : x(0) = 1}.

**Case 1: g pretends to be 1** (Σ_{g(p)≠1} 1/p < ∞). Take Q = 1 and ψ trivial in `docs/pretentious.md`. Oddness of k is only used there to get ψ(−1) = 0, and that is automatic for trivial ψ. So runs have positive lower density.

**Case 2: otherwise.**

*Step 1: μ(A) > 0.*
- **Log means of powers.** For bounded multiplicative h, D(h, 1) = ∞ implies that h has logarithmic mean 0 (Halász).
  - The alternative h ∼ n^{it} with t ≠ 0 cannot occur for μ_k-valued h. It would give 1 = h^k ∼ n^{ikt}, which is impossible.
- **The set H.** Let H = {a ∈ ℤ/k : g^a ∼ 1}. By the triangle inequality for the pretentious distance, H is a subgroup, so H = dℤ/k for some d | k. Since Case 1 is excluded, 1 ∉ H, so d > 1.
- **Reducing to G.** Put G = g^d. G is μ_{k/d}-valued and G ∼ 1, so B_G = {p : G(p) ≠ 1} has Σ_{B_G} 1/p < ∞.
- **Computing μ(A).** On μ_k^ℤ we have 1_A = k⁻¹ Σ_{a} F₀^a. Terms with a ∉ H have log mean 0. Therefore
  μ(A) = k⁻¹ Σ_{j<k/d} m(G^j) = d⁻¹ · dens_log{n : G(n) = 1} ≥ d⁻¹ ∏_{p∈B_G} (1 − 1/p) > 0.
  The inequality holds because every n with no prime factor in B_G has G(n) = 1.
- **Prime k.** If k is prime, then H = {0} and μ(A) = 1/k.

*Step 2: strong stationarity.* By Frantzikinakis–Lemańczyk–de la Rue, *Furstenberg systems of pretentious and MRT multiplicative functions* (arXiv 2304.03121, ETDS), Theorem 2.4, a logarithmic Furstenberg system of a multiplicative f : ℕ → U with trivial rational spectrum is strongly stationary. By their Definition 3.10 this means
- ∫ ∏_j T^{n_j}F_j dμ = ∫ ∏_j T^{r n_j}F_j dμ,
- for all r ∈ ℕ, all n_j ∈ ℤ (repetitions allowed) and all F_j ∈ {F₀, F̄₀}.

Expanding 1_A·T1_A·T²1_A = k^{−3}·Σ_{a,b,c} F₀^a·T(F₀^b)·T²(F₀^c) writes each term as such a product, with n_j ∈ {0, 1, 2}. Hence C(r) := μ(A ∩ T^{−r}A ∩ T^{−2r}A) does not depend on r ≥ 1.

*Step 3: recurrence.* By Furstenberg's multiple recurrence theorem (no ergodicity needed), μ(A) > 0 implies C(r) > 0 for some r ≥ 1. By Step 2, C(1) > 0.

*Step 4: back to integers.* μ, and all the averaging measures, live on the compact set μ_k^ℤ. There the cylinder A ∩ T^{−1}A ∩ T^{−2}A is clopen, so its indicator is continuous. Equivalently, use the polynomial expansion in F₀. So
- C(1) = lim_j E^{log}_{n≤N_j} 1[g(n) = g(n+1) = g(n+2) = 1] > 0. ∎

## Generalisation (Case 2 only)

Case 1 does not extend to length m ≥ 4: if g(2) ≠ 1 and g(p) = 1 for every other p, then among four consecutive integers one is ≡ 2 mod 4, so there is no run of length 4. Such a g has 2-adic rational spectrum.


Steps 2 and 3 work for any length m, using arithmetic progressions of length m in Furstenberg recurrence. So in Case 2 with trivial rational spectrum, g has runs of m consecutive 1s for every m. Consistency remark, not checked in detail: Graham's Λ(k,4) = ∞ counterexamples and the even-k Λ(k,3) = ∞ counterexamples are character-like, so they should have nontrivial rational spectrum. For example, g(p) = χ₃(p) for p ≠ 3 has rational eigenvalues 1/3^s.

## Status of the ingredients

| Step | Source | Checked |
|---|---|---|
| Case 1 | `docs/pretentious.md` (our proof; finite-B version in Lean) | numerically + Lean |
| μ(A) > 0 | Halász; subgroup argument for composite k | standard; refereed internally |
| strong stationarity | FLR 2304.03121, Thm 2.4 and Def 3.10 (text read: statement for multiplicative f : ℕ → U, log averages; Def allows repeated n_j). Their proof uses Tao–Teräväinen (Duke 2019, arXiv 1708.02610) | statement checked against the paper |
| recurrence | Furstenberg 1977 | standard |

An independent adversarial review checked FLR Def. 3.5–3.8, 3.10, Thm 2.4 and its proof in the paper text. Verdict: correct; the four fixes above are applied.
