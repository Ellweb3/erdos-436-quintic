# Kneser-type inverse statements for runs (k = 5): what holds and what does not

> **Review status (independent referee pass, 2026-12-09).** Read the items below together with these corrections.
> - **Theorem A** — correct with gaps: FH (12) is a Cesàro average over primes, TT Prop 2.6 a logarithmic one (they agree once the Cesàro limit exists); use modulus W' = lcm(d, W) in the W-trick; measurability of ω ↦ (K_ω, β_ω) must be stated. "TT Thm 2.7 ergodic version" should read Thm 2.4.
> - **Corollary B** — the inequality is right, but the "in particular" is wrong: no runs gives Σδ ≤ 1 **or** min δ = 0 (e.g. Pol(0, 0.6, 0.6) = 0).
> - **Corollary C** — correct; recovering paper Thm 3 needs μ(A) > 0 (Halász/Delange). "Strictly weaker" is formal only.
> - **Corollary D** — correct; bullet 2 must read "v_p(r) > 0 for some p ∈ S, **or** r ≢ 1 mod the S-part of d", and the recurrence step needs μ(A) > 0.
> - **Example E** — all stated properties are exactly correct, but its rational spectrum {0, 1/2} is **not divisible**, contradicting FLR Cor. 2.2(i)/2.3 for Furstenberg systems of completely multiplicative g. So E is *not* a Furstenberg-system candidate; it only shows that (D₂) cannot be dropped from the Question. The slogan "no Kronecker-data argument can force runs" is **withdrawn**.
> - **New (referee): finite-clock lemma.** If X depends on the clock a only through a mod p^k (plus independent randomness), iterating (D_p) shows X is independent of a; then colour rotation plus Furstenberg recurrence force runs. Any counterexample must use the full p-adic clock.
> - **New (referee): §3 open case for 1-D arcs settled.** For D = 1 and the colour-0 set an arc of length 1/5, M2's relation forces G constant on Z_p, giving 3c = 0, a contradiction: no run-free member, for any p. Higher D / general sets remain open.
> - §0 item 2 is a sketch: relabel HEURISTIC. Scripts live in `scripts/kneser/`, not the scratchpad.


Setting: g : ℕ → μ₅ completely multiplicative, f = log_ζ g, colour j at n means f(n) = j.
(X, μ, T) is a logarithmic Furstenberg system of g along N_j. A_j = {x : x(0) = ζ^j}, A = A_0.
c_j(r) = μ(A_j ∩ T^{−r}A_j ∩ T^{−2r}A_j) is the density of colour-j 3-APs with step r, and c_0(1) is the run density along N_j.

Labels: **PROVED** means proved here from cited theorems, with the citations checked against the source texts in the scratchpad. **MODEL** means proved, but only for an explicit class of stationary processes. **HEURISTIC** and **FALSE** mean what they say. Nothing here has been refereed externally.

Sources and theorem numbers. Numbers for TT come from the arXiv LaTeX of 1904.05096; numbers for FH come from the text of 1804.08556.
- TT = Tao–Teräväinen, *Value patterns of multiplicative functions*:
  - Thm 1.8: weakly stable sets, δ₁+δ₂+δ₃ > 1.
  - Thm 1.9: the critical case Σδ = 1.
  - Thm 2.7: ergodic version.
  - Rem 2.5: local Bohr counterexample.
  - Prop 2.6: limit formula, from Green–Tao–Ziegler.
  - Lemma 3.1: Pollard-type inequality, taken from Tao's Kemperman paper, Cor. 3.
  - Thm 3.2: inverse theorem for Σδ = 1, from Tao's Kneser paper.
- FH = Frantzikinakis–Host:
  - Thm 3.5: TT Duke Thm 1.2, the odd-order vanishing.
  - Thm 3.8, eq. (12): the dilation identity with weights 1 over P_d = {p ≡ 1 mod d}.
  - Thm 1.5(i): no irrational spectrum.

---

## 0. How sumsets enter TT, and the exact point where the argument fails for us

TT have three sets A₁, A₂, A₃ and work in a Kronecker system. On that system they arrange
G = (connected torus) × ℤ/M.
Their hypothesis (uniform distribution in short intervals along every progression qh) makes each fibre density constant:
∫_G F_c(x, a) dx = δ_c for every a ∈ ℤ/M (TT eq. "fmean").

The 3-AP count on each fibre is then a convolution 1_{A₁}*1_{A₂'}*1_{A₃'}(0). Kneser/Pollard on a connected group gives μ(A+C) ≥ min(1, μ(A)+μ(C)). Hence:
- (A₁+A₃) ∩ 2A₂ ≠ ∅ once δ₁+δ₂+δ₃ > 1;
- quantitatively, the count is ≥ ¼(Σδ−1)² (Lemma 3.1).

Why this fails here:
1. **Density.** Here the three densities are 1/5 each.
   - Run-freeness gives only (A+C) ∩ 2B = ∅, i.e. μ(A+C) ≤ 1 − μ(B) = 4/5.
   - Kneser's inverse/stabiliser conclusion needs *small doubling*, μ(A+C) < μ(A)+μ(C) = 2/5.
   - We have no upper bound below 4/5, so neither the Kneser inequality nor any inverse theorem (Kneser, Kemperman, Grynkiewicz, Tao's Thm 3.2, Griesmer, Björklund–Fish) applies. The sumset may legitimately be twice as large as the Kneser bound.
   - **This is the precise failure point.** Any Kneser-type argument needs Σδ ≥ 1, i.e. colour classes of density ≥ 1/3.
2. **Weak stability.** {g = 1} is not weakly stable in TT's sense (Def. 1.6) unless g pretends to ζ^{cΩ(n)} (PROVED, elementary).
   - Def. 1.6 needs a single B_x with 1_A(n) ≈ 1_{B_x}(pn) for p ∤ n, for every p.
   - If f(p) = c_p, then B_x ∩ pℕ must look like {g = ζ^{c_p}}.
   - For m = pqn with c_p ≠ c_q this is contradictory. If Σ_{q: c_q≠c} 1/q = ∞ for every c, the error tends to 1.
   - So TT's theorems apply directly only to labellings that are "Ω mod 5 up to summable corrections". For general g one must use all five colours jointly, which §1 does via FH (12).
3. **Rational spectrum.** TT's uniformity hypothesis kills the rational spectrum: fibre densities are constant in a. A counterexample has rational spectrum (paper Thm 3). In the language below, its fibre densities δ(a) are allowed to vary.

**Z/5 sanity check (part (b)).** In ℤ/5, singletons A, B, C satisfy Cauchy–Davenport with equality, |A+C| = 1 = |A|+|C|−1. Vosper's theorem needs |A|, |C| ≥ 2. So every configuration is "extremal", and the extremal-structure theory says nothing at density 1/5.
- If all three sets equal the same S (a colouring periodic mod 5), then (S+S) ∩ 2S ⊇ 2S ≠ ∅ trivially. The only escape is that a single colour never occupies three consecutive residues.
- Periodic completely multiplicative colourings are character-like and are handled by paper Thm 2.
- Conclusion for (b): the best density threshold obtainable by this sumset method is Σδ > 1, and it is sharp for general sets (TT Rem. 2.5). The Kneser extremal (Bohr/periodic) configurations at Σδ = 1 are not what governs Σδ = 3/5.

---

## 1. PROVED: a Kronecker formula for c_j(r), and its Kneser corollary

Setup on each ergodic component.
- Let μ = ∫ μ_ω dP(ω) be the ergodic decomposition.
- For a component ω, let K = K_ω be its Kronecker factor: a compact monothetic group with rotation α.
- K₀ is the identity component of K, and Ω = K/K₀ is profinite monothetic. Ω is dual to the rational eigenvalues of the component.
- π : K → Ω is the projection and β = π(α).
- f_j = E(1_{A_j} | K), with values in [0, 1].
- Ψ_j(s) = ∫_K f_j(x) f_j(x+s) f_j(x+2s) dx. It is continuous in s (L¹-continuity of translation) and ≥ 0.
- Let d be the integer from FH Thm 3.8 for f₁ = g. It is a common period of the characters that powers of g weakly pretend to; d = 1 if there are none.
- U_d = {u ∈ Ẑ^× : u ≡ 1 mod d} with its Haar probability measure.

**Theorem A.** For every log Furstenberg system, every colour j and every r ≥ 1,

  c_j(r) = ∫ dP(ω) ∫_{U_d} ( ∫_{π^{-1}(r u β)} Ψ_{j,ω} dHaar_{coset} ) du.

*Proof.*
1. **Dilation identity.** Expand 1_{A_j} = 5^{-1} Σ_a ζ^{-ja} F₀^a. Every term of 1_{A_j}·T^r1_{A_j}·T^{2r}1_{A_j} is a monomial ∏ T^{h_i}F_i with h_i ∈ {0, r, 2r} and F_i ∈ {F₀, F̄₀}; repetitions are allowed in FH (12). FH (12) gives c_j(r) = E_{p∈P_d} c_j(pr), a Cesàro limit over primes p ≡ 1 mod d that exists by FH.
2. **From primes to integers.** TT Prop 2.6 says E_p A(p) = lim_w lim_P E_{n≤P,(n,W)=1} A(n) for A(n) = ∫ F₁(T^n·)F₂(T^{2n}·)F₃(T^{3n}·). Its proof (W-trick, splitting into classes b mod W, Gowers uniformity of W-tricked Λ via Green–Tao–Ziegler, generalised von Neumann) applies verbatim to:
   - the pattern (0, nr, 2nr);
   - primes restricted to p ≡ 1 mod d, keeping only classes b ≡ 1 mod d with d | W.

   So c_j(r) = lim_w lim_N E_{n≤N, n≡1(d), (n,W)=1} c_j(nr).
3. **Ergodic decomposition.** Write c_j(nr) = ∫ c_{j,ω}(nr) dP. The inner limits exist component by component (Furstenberg). Dominated convergence moves both limits inside.
4. **Kronecker factor.** On a component, average over n = b + W'k with W' = lcm(d, W).
   - This is a 3-term average for S = T^{W'r}. For ergodic T, the factor generated by S-eigenfunctions equals the T-Kronecker factor: an S-eigenspace is finite-dimensional and T-invariant, so it splits into T-eigenfunctions.
   - So the Kronecker factor is characteristic (Furstenberg), and the k-average equals ∫_{W'rK} Ψ(brα + y) dHaar(y).
   - Here W'rK = cl(ℤ W'rα), and rotation by W'rα on it is uniquely ergodic.
   - Because K₀ is connected, it is divisible, so W'rK ⊇ K₀.
   - Averaging over admissible b and letting w → ∞, the Ω-part of the step is distributed as the pushforward of Haar on U_{d,w} = {u : u ≡ 1 (d), u_p ∈ ℤ_p^× for p ≤ w} under u ↦ ruβ. As w → ∞ this tends to the pushforward of Haar(U_d).
   - The K₀-part is Haar. Continuity of Ψ gives the formula. ∎

**Corollary B (Kneser/Pollard on fibres).** Let δ_{j,ω}(a) be the mean of f_j over the coset π^{-1}(a). This is the conditional probability of colour j given the profinite clock a. Then

  c_j(r) ≥ ∫ dP ∫_{U_d} ∫_Ω Pol(δ(a), δ(a + ruβ), δ(a + 2ruβ)) da du,

where Pol is TT Lemma 3.1's bound:
- Pol = ¼·max(Σ−1, 0)² if Σ ≤ 1 + 2 min;
- Pol = min·(Σ−1−min) otherwise.

In particular, if g has no runs, then for P-a.e. ω and a.e. (u, a):

  δ_{0,ω}(a) + δ_{0,ω}(a+uβ) + δ_{0,ω}(a+2uβ) ≤ 1.

*Proof.* Fix the coset representatives. The inner integral over a K₀-coset of steps is a triple integral ∫∫F₁(z)F₂(z+t)F₃(z+2t) on K₀, with F_i the fibre functions. A cocycle in K₀ only translates the F_i, which changes nothing. K₀ is an inverse limit of tori. Apply Lemma 3.1 to E(F_i | torus quotient): this keeps the means, and the triple integrals converge in L¹. When K₀ is trivial, the integral is simply δ₁δ₂δ₃. ∎

**Corollary C (strengthens paper Thm 3 for m = 3).** Suppose some log Furstenberg system of g has a set of ergodic components of positive P-measure with:
- trivial rational spectrum (Ω_ω = 0), and
- μ_ω(A) > 0.

Then c_0(1) > 0, i.e. runs have positive upper log density.

*Proof.* On such a component, ν is Haar on K, which is connected, hence totally ergodic. So the component contributes ∫∫ f(x)f(x+s)f(x+2s) dx ds. This equals lim_N E_{n≤N} ∫ f T^n f T^{2n} f, which is > 0 by Furstenberg. All other components contribute ≥ 0. ∎

Notes on Corollary C:
- Trivial global rational spectrum is equivalent to a.e. component having trivial rational spectrum (assemble eigenfunctions measurably). So C needs only a positive-measure set of components, which is strictly weaker than the hypothesis of Thm 3.
- C does not use FLR Thm 2.4. It uses FH (12), GTZ and Furstenberg instead.
- It is limited to length 3, because the Kronecker factor is characteristic only there.

**Corollary D (exact "gcd structure", answering (a); no Tao two-point or TT-periodicity hypotheses).**
- Let S be the set of primes p such that the p-part of Ω_ω is non-trivial for a positive-measure set of ω.
- Suppose r, r' satisfy, for every p ∈ S: v_p(r) = v_p(r') and r'/r ≡ 1 mod p^{v_p(d)} in ℤ_p.
- Then c_j(r) = c_j(r') for all j.

*Proof.* The image of r'/r in ∏_{p∈S} ℤ_p lies in the projection of U_d. Multiplication by it preserves the pushforward of Haar(U_d). Apply Theorem A. ∎

Consequences for a run-free g:
- c_0(r) = 0 for every r coprime to S with r ≡ 1 mod the S-part of d.
- By recurrence, some r with c_0(r) > 0 must have v_p(r) > 0 for some p ∈ S.
- If g does not weakly pretend to any character (d = 1) and S = {p}, then c_0(r) depends only on v_p(r) exactly. This is the paper's §6 item 3 made exact and unconditional.

**Answer to (a), the "stabiliser".** The zero set of c_0 contains a full orbit of the *multiplicative* unit group U_d acting on the clock Ω. So the Kneser stabiliser has an exact analogue: invariance of c under multiplication by units of the profinite clock. That is the only periodicity we can prove, and it is weaker than what is needed: it holds for every g, run-free or not.

**Colour symmetry (PROVED, used for (c)).** Either g weakly pretends to a Dirichlet character (in FH's sense ∼), or c_j(r) does not depend on j in every log Furstenberg system.

*Proof.* Since 5 is prime, if some power g^s with s ≢ 0 satisfies g^s ∼ χ, then g = (g^s)^{s'} ∼ χ^{s'} (FH Lemma 3.4(iii)). Otherwise every unbalanced correlation S_{abc} with a+b+c ≢ 0 vanishes (FH Thm 3.5), and c_j = 125^{-1} Σ ζ^{-j(a+b+c)} S_{abc} loses its j-dependence. ∎

---

## 2. FALSE: "the Kronecker / averaged data force runs at density 1/5"

**Example E (MODEL, exact).** Let θ, α be Haar on 𝕋 and a uniform on ℤ/2, all independent. Define

  X_n = ⌊5·{θ + nα − [(n+a) odd]/4}⌋ ∈ ℤ/5.

Properties:
- (i) P(X_n = X_{n+1} = X_{n+2}) = 0 for every colour.
  - The second difference of the twist is ±1/2 for every odd step.
  - Three points in one half-open arc of length 1/5 have z₀ − 2z₁ + z₂ ∈ (−2/5, 2/5) mod 1, which cannot equal 1/2.
  - This holds pointwise, not just almost surely.
- (ii) Each colour has density 1/5, also conditionally on a. So δ ≡ 1/5 and Corollary B is satisfied with room to spare.
- (iii) Each pair (X_0, X_r), r ≥ 1, is uniform on (ℤ/5)², also given a. Reason: rα is Haar and independent of θ.
- (iv) The law is invariant under colour rotation, θ → θ + 1/5. So all unbalanced correlations vanish.
- (v) For every odd prime q, (X_{qh})_h has the same law as X. Reason: qα is Haar and the parity of qh + a equals the parity of h + a.
  - So FH's identity (12) holds prime by prime for d = 1.
  - In the axioms of `padic.md`, (D_q) holds for all q ≠ 2.
- (vi) Mono 3-APs with even step exist with probability 0.1. A simulation gives 0.097, as recurrence requires.

E is a Kronecker system on 𝕋 × ℤ/2 (mixed over α). It is TT Rem. 2.5 recoloured.

It satisfies every averaged constraint known to follow from multiplicativity (Tao two-point, TT odd-order, FH dilation, colour symmetry, the local triple law), and it has no runs. Therefore:
- **No statement depending only on the Kronecker factor, the pair laws and averaged dilations can force runs at density 1/5.**
- In particular the Kneser route, in any form that sees only Kronecker data, cannot prove Λ(5,3) < ∞.

What kills E is the **exact** dilation at p = 2.
- For any completely multiplicative g and every r, the following identity is trivial:
  E^log 1_{r|n} 1[g(n) = g(n+r) = g(n+2r) = ζ^j] = r^{-1} c_{j−f(r)}(1).
- In E with r = 2, the step-2 progressions inside one parity class form a pure rotation. They are monochromatic with positive probability whichever parity "2 | n" is, so E violates (D_2).
- Theorem A cannot see this. FH (12) averages over primes, and the coupling "the start is divisible by p" is lost.

---

## 3. MODEL: Bohr colourings twisted by a p-adic phase

Class of models:
- X_n = 1_E(θ + nα + φ(a + n)) for colour 0, with θ and α Haar on 𝕋^D, a Haar on ℤ_p, all independent.
- E ⊂ 𝕋^D has positive measure, and φ : ℤ_p → 𝕋^D is measurable.
- This is "local Bohr set + hidden p-adic clock".

Key computations:
- With s = α + φ(a+1) − φ(a) and F(x, h) := φ(x) − 2φ(x+h) + φ(x+2h):
  P(X_x = X_{x+h} = X_{x+2h} = 1 | a = x) = N_{F(x,h)}(E),
  where N_Δ(E) = ∫∫ 1_E(z) 1_E(z+s) 1_E(z+2s+Δ) dz ds.
- N_Δ is continuous in Δ, and N_0(E) > 0 (Furstenberg).
- So runs are absent iff F(x, 1) ∈ B_E := {Δ : N_Δ = 0} for a.e. x. B_E is closed and misses a neighbourhood of 0.

**Prop M1.** If φ is completely multiplicative on ℤ_p∖{0} with φ|_units continuous (the deterministic-character case of `padic.md`, now with Bohr fibres and 𝕋^D-valued, possibly irrational φ(p)), then runs exist.

*Proof.* φ|_units = κ has finite image. Let N be large.
- p odd: take a = p^N t, so F = Nφ(p) + κ(t) + κ(2). Choose t ∈ 2^{-1}·ker κ, which gives F = Nφ(p). This lies in any neighbourhood of 0 for infinitely many N (recurrence of rotations).
- p = 2: take a = 2^N t with t = 1, which gives F = (N+1)φ(2). Again close to 0 for infinitely many N.
- Each such set of a has positive measure. ∎

**Prop M2.** Suppose that for every prime q (including p), φ(qx) − φ(x) is affine: A_q + χ_q(x), with χ_q a continuous homomorphism. This is the natural form of (D_q), (D_p) in this class, and it fails for E at q = 2.
- Then F(qx, qh) = F(x, h). By density of ℕ in ℤ_p^× and L¹-continuity of the action, F(x, h) = G(x/h) a.e., for some measurable G on ℚ_p.
- From Δ²_{mh} = (1 + S^h + … + S^{(m−1)h})² Δ²_h one gets G(r/m) = Σ_{j=0}^{2m−2} w_j G(r+j), where w_j are the triangular weights.
- If G is a.e. constant (= c) on ℤ_p, take r ∈ 6ℤ_p. The relations for m = 2, 3 give 3c = 8c = 0, so c = 0, so runs exist.
- Example E has F = h²/2, which is not a function of x/h. This is consistent with E violating M2's hypothesis.

**OPEN (sharp model-level question).** Is there a non-constant measurable G on ℚ_p, arising as F = Δ²φ for some φ, with G(x/h) = F(x, h), G(ℤ_p) ⊂ B_E, and G ∉ B_E on a set of positive measure outside ℤ_p? If no, then local Bohr obstructions with a p-adic clock are fully excluded. That is a precise form of the HEURISTIC in `bohr_obstruction.md`. It would still not be a theorem about Furstenberg systems of g: the models assume α is Haar and independent of θ, and a single Bohr layer.

---

## 4. Part (c): what transfers between colours (PROVED unless marked)

- **Exact dilation.** g(n) = g(n+1) = g(n+2) = ζ^j if and only if (rn, rn+r, rn+2r) is monochromatic of colour j + f(r). Dilation turns runs into 3-APs of step r whose start is divisible by r. It never maps runs to runs: consecutiveness is destroyed. There is no transfer of a colour-j run to a colour-0 run, because multiplying by m with g(m) = ζ^{−j} gives a 3-AP of step m.
- **Asymptotic transfer.** Unless g weakly pretends to a character, c_j(1) is the same for all j (colour symmetry, §1). So positive upper log density of runs of some colour is equivalent to the same for colour 0. This is an equivalence of densities only, not of existence.
- **"Some colour" is not trivially easier.**
  - For k = 2 it fails: g = χ₃ with g(3) = +1 has no monochromatic consecutive triple of either sign, since every window contains n ≡ 1 and n ≡ 2 mod 3.
  - For k = 5, numerically (see below), the colour-blind problem is easier to force but is still not small.

---

## 5. Numerics

Scripts are in `scripts/kneser/`. Pure Python, total time under 15 minutes.

**Certificate labelling (paper Table 1), n ≤ 2·10⁶.**

| colour | first monochromatic triple | number of triples | number of n with this colour |
|---|---|---|---|
| 0 | none | 0 | 35 804 |
| 1 | 29 | 12 240 | 753 183 |
| 2 | 1 271 | 129 941 | 802 439 |
| 3 | 104 747 | 1 108 | 314 622 |
| 4 | none | 0 | 93 952 |

- At reachable scales, colour 0 has density 0.018, not 0.2.
- Colour symmetry is asymptotic only. The ζ^{Ω}-type mean decays like (log x)^{cos(2π/5)−1} = (log x)^{−0.69}.
- So finite-range counterexamples live far from the δ = 1/5 regime where TT/Kneser reasoning applies. This is another reason the density-sum picture says nothing about Λ(5,3) numerically.

**Local search, identical algorithm, random starts, n ≤ 2·10⁵, 6 trials each.**

| target | best first triple |
|---|---|
| colour 0 | 67 123 |
| any colour | 1 664 |

From structured starts, the any-colour search stalls at about 550–1700.

**Exact constraint search for "no monochromatic triple of any colour in [1, N]".**
- Method: primes > (N+2)/2 are eliminated as free variables, then depth-first search; each solution is checked independently.
- N = 10⁴ is satisfiable: the search found a labelling with no monochromatic consecutive triple of any colour below 10⁴ (output in `kn/any10k.txt`, based on f(3) = 1 with most other labels 0).
- N = 3·10⁴ timed out after 300 s.
- So the colour-blind problem is finite-range hard as well. Local search badly underestimates it.

---

## Verdict

**Proved.**
- c_j(r) is a functional of the Kronecker factors of the ergodic components, evaluated on steps r·(units ≡ 1 mod d) (Theorem A).
- Hence Kneser/Pollard gives a fibrewise density inequality (Corollary B).
- Positive-measure connected components force runs (Corollary C, which strictly extends Thm 3 for m = 3).
- c is exactly invariant under multiplication of r by clock units (Corollary D).

**False / impossible.** No Kneser-type inverse statement using only Kronecker data and averaged multiplicativity can force runs at density 1/5. Example E satisfies all of it and has no runs. Kneser's stabiliser needs Σδ ≥ 1, and we have 3/5.

**Where to push.** The exact identity at r | n (failure of (D_p)) is the one piece of information outside the Kronecker formula. §3 reduces the Bohr-with-clock model class to the functional equation for G, which is open.
