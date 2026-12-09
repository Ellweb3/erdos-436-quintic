# Rotation ("local Bohr") obstructions cannot avoid 000

**Context.** Tao–Teräväinen (arXiv 1904.05096, §1) prove that ω(n) mod 3 attains all 27 length-3 patterns. They explain why their method fails when the colour densities sum to less than 1, which for us means 3 × 1/5 = 3/5. In that regime the colour classes "could theoretically be local Bohr sets". At scale x the colouring would then look like a rotation:

g(n + h) = c(θ_n + h·α_n) for |h| ≤ H,

where c : T^d → Z/5 is measurable and every colour class has positive Haar measure. Such a colouring can avoid three equal consecutive colours for a *fixed* α. Take d = 1, c = ⌊5θ⌋ and 1/10 ≤ ‖α‖ ≤ 4/10: then θ, θ + α, θ + 2α never lie in one arc of length 1/5.

**Observation (heuristic, model level).** Multiplicativity rules this out when the frequency α ranges over T^d.
- Restricted to multiples of p, g(p(m+h)) = g(p)·g(m+h). Comparing scale x with scale x/p therefore gives α_{x/p} = p·α_x, up to a colour rotation.
- With logarithmic averaging, scales x and x/p carry the same weight. So the distribution ν of the frequency α is invariant under α ↦ pα for every prime p, and hence under α ↦ nα for every n ≥ 1.
- For any α in supp ν, all multiples nα are in supp ν. By Dirichlet's simultaneous approximation, inf_n ‖nα‖ = 0. So 0 ∈ supp ν, and every neighbourhood of 0 has positive ν-measure.
- Suppose θ is uniform given α (stationarity of the rotation). Then P(c(θ) = c(θ+α) = c(θ+2α) = 0) → Haar(c⁻¹(0)) > 0 as α → 0, by L¹-continuity of translation. Hence monochromatic triples have positive density.

**What escapes.** The argument needs a rotation acting on *all* positions. Periodic structures with exceptions on residue classes escape it, because there the restriction to multiples of p is not the same rotation.
- Example: χ₃-type colourings. They avoid 000 for even k, and they are exactly the rational-spectrum / p-adic odometer case.
- So the only obstruction left in `reduction.md` is p-adic: the colour depends on the p-adic digits of n, as the valuation v_p(n) does.
- For a single character, or a character with Σ 1/p < ∞ exceptions, the p-adic case is ruled out by `pretentious.md`.
- What remains is p-adic structure combined with genuinely non-pretentious randomness.

**Status.** This is a heuristic about a model class, not a theorem about all g. Turning it into one would need three things:
- the full structure of local correlations in short intervals, where the Fourier uniformity Tao–Teräväinen mention is open;
- nilsequence versions of the rotation, where an analogous ×n-invariance argument should apply to nilrotations;
- a treatment of the coupling between θ and α.
