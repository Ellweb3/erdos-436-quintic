# What a counterexample for k = 5 must look like

This file combines `pretentious.md`, `conditional.md` and known theorems. It describes what a hypothetical g with **no** run g(n) = g(n+1) = g(n+2) = 1 must look like.

Setting:
- g is completely multiplicative and μ₅-valued;
- (X, μ, T) is any logarithmic Furstenberg system of g (along N_j);
- A_c = {x(0) = c} and C_c(r) = μ(A_c ∩ T^{−r}A_c ∩ T^{−2r}A_c);
- S_{abc}(r) = lim_j E^{log}_{n≤N_j} g^a(n) g^b(n+r) g^c(n+2r).

## Properties forced on a counterexample

1. **Not pretentious.** g pretends to no Dirichlet character, by `pretentious.md`.
2. **Rational spectrum in every system.** Every logarithmic Furstenberg system has nontrivial rational spectrum, by `conditional.md`.
3. **It is p-adic.** By FLR Cor. 2.3 (needs f(p) ≠ 0, true since |g| = 1), if 1/p ∈ Spec for a prime p, then every q/p^s ∈ Spec. Any nonzero rational eigenvalue q/m gives 1/p ∈ Spec for each prime p | m, because the spectrum is closed under multiplication by integers. So the hidden rotation contains a full p-adic odometer ℤ_p for some prime p.

**Under strong non-pretentiousness**, i.e. inf_{χ: cond ≤ log x, |t| ≤ x} D(g, χ n^{it}; x) → ∞, the following also hold:

4. **Pairs are independent at every distance.** Two-point logarithmic Chowla holds for non-pretentious g^a (Tao 2016). So for every r ≥ 1 the pair (g(n), g(n+r)) is uniform on μ₅².
5. **Only balanced triples survive.** For a + b + c ≢ 0 mod 5, g^{a+b+c} is non-pretentious, so S_{abc}(r) = 0. This is the odd-order case of Tao–Teräväinen (arXiv 1708.02610). Since 5 is prime, the product is non-pretentious whenever g is. Therefore:
   - C_c(r) = 125⁻¹ (1 + Σ S_{abc}(r)), the sum running over the 12 balanced triples a, b, c ≠ 0 with a + b + c ≡ 0;
   - C_c(r) does not depend on the colour c.
6. **Correlations depend only on gcd.** C(r) is a uniform limit of periodic functions of r (Tao–Teräväinen, Duke 2019, as FLR Thm 4.5). With the prime-dilation identity of Frantzikinakis–Host (arXiv 1804.08556, Thm 3.1), C(r) = E^{log}_p C(pr) for balanced terms. Primes are equidistributed in reduced classes, so C(r) ≈ Φ(gcd(r, Q)) for some modulus Q built from the primes in property 3.
7. **Some difference works, but not 1.**
   - Furstenberg recurrence plus the mean of C over r gives E_r C(r) = 1/125, using Fourier uniformity of non-pretentious g (Montgomery–Vaughan / Daboussi–Delange type).
   - A counterexample needs Φ(1) = 0, i.e. C(r) = 0 for all r coprime to Q, while Φ(d) > 0 for some d | Q, d > 1.
   - Exactly as in the hidden-rotation picture, runs with gaps divisible by d exist, but runs with gap 1 do not.

## Local constraints cannot rule this out

Put D₁ = Y − X and D₂ = Z − Y for the triple (X, Y, Z) = (f(n), f(n+r), f(n+2r)) ∈ (ℤ/5)³. Properties 4–5 only require that:
- the law is invariant under adding a constant to all three;
- the three pair marginals are uniform.

The following law satisfies both and gives **zero** mass to the diagonal X = Y = Z:
- X is uniform, D₁ is uniform and independent of X, and D₂ = 2D₁ + 1;
- then D₁, D₂ and D₁ + D₂ = 3D₁ + 1 are each uniform, so the pair marginals are uniform;
- the diagonal requires D₁ = D₂ = 0, which is impossible.

The "gcd" structure in property 6 is also consistent with the prime-dilation identities, since those only average over primes. So a proof of finiteness must use global multiplicative information beyond properties 1–7: some way to move from gap d back to gap 1. That step is the open core of Erdős #436 for k = 5.

## Caveats

- Properties 4–6 assume strong non-pretentiousness. μ₅-valued g that are non-pretentious but *weakly* pretentious (MRT-type) are not covered here. FLR Thm 2.20 shows their S¹-valued MRT examples have trivial spectrum, but that is not a general theorem.
- These are research notes, reviewed only internally.
