# The p-adic obstruction: what a model avoiding 000 must satisfy

**The model.** Suppose (by `reduction.md`) the only rational spectrum is p-adic. A model is a probability measure on ℤ_p × (ℤ/5)^ℤ, with points (a, X). Here a stands for "n mod p^∞" and X_h for f(n+h). The axioms below are what log-averaged Furstenberg limits of a completely multiplicative g with no q-adic spectrum for q ≠ p satisfy.

- **(S)** Stationarity: (a+1, TX) has the same law as (a, X). The marginal of a is Haar.
- **(D_q)** For a prime q ≠ p: (a/q, (X_{qh})_h) has the same law as (a, X + c_q). The variable n mod q is independent of everything, so conditioning on q | n is harmless.
- **(D_p)** Conditioned on a ∈ pℤ_p: (a/p, (X_{ph})_h) has the same law as (a, X + c_p).
- **(R)** Colour rotation: (a, X + 1) has the same law as (a, X). This is the vanishing of unbalanced correlations, including periodic twists.
- **(P)** Pairs: given a, each pair (X_0, X_r) is uniform on (ℤ/5)². This is Tao's two-point log-Chowla in affine form, E^{log} g₁(q n + b)·g₂(q n + b + r), which covers conditioning on residue classes mod p^s.

**Goal.** P(X_0 = X_1 = X_2) = 0.

## Facts

**1. The deterministic part must be a character.** This is rigorous at the model level.

Suppose X_h = P(a+h) + (noise independent of a), with P : ℤ_p → ℤ/5 measurable. Then on the units, P(qz) = P(z) + c_q for every prime q ≠ p.
- These primes generate a dense subgroup Γ of ℤ_p^× (Dirichlet).
- So e(P/5) is a measurable eigenfunction of a dense translation action on a compact group.
- Expanding in Fourier series forces it to be a continuous character.
- Hence P = ψ(unit part) + c·v_p, the character case of `pretentious.md`, which has runs.

So any obstruction needs **noise correlated with a**. It cannot come from a deterministic p-adic labelling.

**2. Independent noise gives runs.** Suppose X_h = P(a+h) + Y_h with Y independent of a. Then:
- Y satisfies (D_q) and (D_p) by itself, so it is strongly stationary.
- So Y has trivial rational spectrum (FLR), and by `conditional.md` it has monochromatic triples.
- By the character theorem (e.g. a ≡ −1 mod p^{5s}, with the middle unit part in ker ψ), the set of a where P(a) = P(a+1) = P(a+2) has positive Haar measure.
- On that set X is monochromatic whenever Y is, and Y is independent of a.
- Therefore X has runs. This confirms the earlier numerics.

**3. Transport of monochromatic triples.** Let F_r(a) = P(X_0 = X_r = X_{2r} | a). Then:
- by (D_q), F_{qr}(a) = F_r(a/q) for q ≠ p;
- by (D_p), F_{pr}(a) = F_r(a/p) when a ∈ pℤ_p.

If F_1 ≡ 0, then:
- (a) F_r ≡ 0 for every r coprime to p: no monochromatic 3-AP with difference prime to p, at any position.
- (b) A monochromatic 3-AP (a, a+d, a+2d) needs v_p(a) < v_p(d). So all three terms have the same valuation i, and after dilating i times they are p-adic units with difference divisible by p.
- (c) By Furstenberg recurrence, such APs must exist with positive measure. So the obstruction is: **monochromatic triples only inside a single residue class mod p, never across consecutive positions.**

**4. The triple law is locally consistent.** Given a, the triple (X_0, X_1, X_2) must have uniform pair marginals (P) and be rotation invariant (R). The law in `reduction.md` (D₂ = 2D₁ + 1) satisfies both and has no monochromatic triple. Facts 3(a)–(c) are consistent with it.

## Conclusion

A counterexample for k = 5 would be a multiplicative 5-colouring with the following properties:
- its "large prime" randomness is correlated with the p-adic position of n;
- colours of pairs are independent, even inside residue classes;
- monochromatic 3-APs occur only with step divisible by p, between p-adic units.

We could not rule this out, and building a full model (all windows, all primes q, consistent with (S), (D), (R), (P)) is a genuine construction problem of the kind in Sawin's arXiv:1809.03280. We see no obstruction at the level of triples.

**A natural target for either direction.** Is there a stationary process (a, X) satisfying (S), (D_q), (D_p), (R), (P) with F_1 ≡ 0?
- If no, finiteness of Λ(5,3) follows for all strongly non-pretentious g with p-adic spectrum.
- If yes, current correlation methods cannot settle Erdős #436.
