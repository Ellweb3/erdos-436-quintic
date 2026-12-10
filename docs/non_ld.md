# Beyond LD families: a Kronecker formula for runs, multiplicative Bohr models, and fibre-varying colourings

> **Review status (independent referee, 2026-12-09): ACCEPT WITH RESERVATIONS.** Lemma U (§2), Theorem K
> (§3), Corollaries K1–K3, Theorem M (§4), Corollaries 4.2–4.3, Theorem M* (§5), Propositions 5.1–5.4
> (LD*(3,1) ⇔ B₂ on 𝕋^D × ℤ/3, Kneser 1/4), Proposition 6.1 (s_q=1), Theorem 6.2: **CORRECT**
> (proofs re-derived; normalisation check and SAT logs verified; mod-3 arithmetic re-checked).
> **Corrections applied below:**
> (i) §3.1 Markov formula had a spurious factor 1/5; correct formula (1/5 + (4/5)(−1/4)^m)² and value
> 1/16 at m=2 substituted. Qualitative conclusion (D_2 violation, limit 1/25) was already correct.
> (ii) §5.5 "max min(|A|,|B|) = ⌊N/5⌋ for P₂" overclaimed: data show 2 at N=15 (not 3) and 4 at N=25
> (not 5). Corrected to state the sup ratio 1/5 and note the values match ⌊N/5⌋ when 10 | N.
> Proposition 5.2 (explicit P₂ colourings) independently verified.
> **Not checked:** §6 Theorems K and M "extend" to Q_P (sketch only); §6.4 skew products remark.

Scope: the Model Question `q:model` of `paper/erdos436.tex` asks about **all** stationary processes (a, X) on
ℤ_p × (ℤ/5)^ℤ with the axioms (S) stationarity with Haar clock, (D_q) for every prime q ≠ p, (D_p) conditionally
on a ∈ pℤ_p, (R) colour rotation, (U) pair uniformity given a. Everything proved so far concerns the LD(p, s)
families X_n = c(θ + nα + C(uℓ(a+n))) (`dp_axiom.md` §7, `ld_families.md`, `torus_d2.md`, `cov_limit.md`).
This note asks which processes outside that family are controlled, and by what.

Labels:
- **PROVED**: complete proof here; results of other notes are cited by name.
- **NUMERICAL**: exact computation (SAT with an independent re-check of every witness, or branch-and-bound).
  Scripts in `scripts/non_ld/`, raw output in its `RESULTS_*.txt`; the Rust search is `search/src/bin/pairp2.rs`.
- **HEURISTIC / OPEN**: as stated.

Notation (as in `problem_b.md`, `dp_axiom.md`): for colourings c¹, c², c³ : K → ℤ/5 of a compact abelian group K,
N(c¹, c², c³) := Σ_j ∫∫ 1[c¹(z) = j] 1[c²(z+s) = j] 1[c³(z+2s) = j] dz ds, and N_c(Δ) = N(c, c, c(·+Δ)), B_c = {N_c = 0}.
For a fuzzy colouring f = (f_j) : K → simplex the same formula with f_j in place of 1[c = j] defines N_f.

---

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | **Lemma U.** (S) + (U) ⇒ on almost every ergodic component μ, μ(X_0 = j \| a) = 1/5 for every colour j | PROVED |
| 2 | **Theorem K (Kronecker formula).** Under (S) + all (D_q) + (D_p), P(X_0=X_1=X_2) is an explicit functional of the Kronecker factors of the ergodic components and of f_j := E(1[X_0=j] \| Kronecker). Weak-mixing parts, nilfactors and non-Kronecker parts of compact extensions enter **only** through f. For v = 0 only (S) and the (D_q), q ≠ p, are used | PROVED |
| 3 | Without (D) the statement is false: a mixing Markov chain has no runs, while its Kronecker factor predicts 1/25. The Kronecker factor is characteristic only for *averages over the step*; (D) is what turns step 1 into such an average | PROVED (example) |
| 4 | **Corollary K2.** If a.e. component is relatively weakly mixing over the clock (Kronecker factor = σ(a)), then P(run) = **1/25** exactly. **K3.** Two processes with (S), (D) and the same Kronecker shadows have the same P(run) | PROVED |
| 5 | **Theorem M.** Multiplicatively equivariant Bohr models X_n = c(θ + nα + F(τ_{a+n} ω)), τ any measurable action of the monoid ℤ_p∖{0} (unit part of any depth, valuation-dependent twists, mixtures; LD(p,s) is the case τ_{p}=id, W finite): all axioms hold, and if p is odd and the model is run-free then **d(ω), 2d(ω) ∈ B_c** with d(ω) = F(τ_2ω) − F(ω). So every such model is a Problem B₂ instance and inherits m(E) ≤ 0.23857 on every torus and the conditional exclusions. Same for noisy/fuzzy versions (via K3) | PROVED |
| 6 | **Fibre-varying colourings** X_n = c_{τ_{a+n}ω}(θ + nα) (class 𝓜*, e.g. LD*(p,s)): all axioms hold (balanced c_ω), and run-freeness gives a *pattern system* on the colourings C_y = c_{τ_yω} (Theorem M*), **not** a single-set B₂ problem | PROVED |
| 7 | The two "{d, 2d}" patterns alone (Problem P₂) **are solvable with five colours**: c(x) = ⌊5{2x}⌋, c′(x) = 2⌊5x⌋ − 2 mod 5. So the B₂ reduction (`ld_families.md` Cor. 2) is special to translates; for 𝓜* the other patterns (±e) are essential | PROVED (explicit) + NUMERICAL |
| 8 | LD*(3,1) ⇔ Problem B₂ on the **disconnected** group 𝕋^D × ℤ/3 with d = (0,1), sets supported off the zero fibre. Kneser: mean fibre density ≤ 1/4 (≤ 1/6 on 𝕋 without ½-periodicity) | PROVED |
| 9 | Exact searches: LD*(3,1) has no balanced 5-colouring by cells for N ∈ {10, 15, …, 60, 70, 80} (1-D) and on 5×10, 6×10, 10×10, 12×10, 10×15; LD*(3,1,m) (valuation classes, m = 2, 3), LD*(5,1), LD*(7,1), LD*(3,2), LD*(5,2): UNSAT in every case run (table §5.5). Single colour of LD*(3,1): max min(\|A\|, \|B\|) = ⌊N/6⌋ for 6 ≤ N ≤ 94, against ⌊N/5⌋ for P₂ | NUMERICAL (exact) |
| 10 | Several primes: a hidden q-adic LD clock violates (D_q); the natural model for spectrum at several primes is the question Q_P with clock ℤ_P = ∏_{p∈P} ℤ_p. LD_P families reduce to B₂ (Theorem 6.2); Theorems K and M extend | PROVED (6.1 for s_q = 1 only) |
| 11 | Labellings reading ℓ at two places, φ(x) = C(uℓ(x)) + D·[ℓ(x) = ℓ(x+1)], violate (D_2) | NUMERICAL (exact up to 10⁻⁵) |
| 12 | Open: whether the Kronecker shadow of a general process with the axioms is of 𝓜* form; general "Problem S" (§3.4) | OPEN |

**Bottom line.**
- *Structure theorem (proved).* For any process satisfying (S) and (D), runs are a Kronecker-factor phenomenon (Theorem K). Weak mixing, nilsystem and other non-Kronecker components cannot prevent runs; they can only blur the colouring into a fuzzy colouring f of the Kronecker group. A component that is weakly mixing relative to the clock contributes exactly the Chowla value 1/25.
- *What reduces to B₂ (proved).* Every model whose Kronecker shadow is a fixed (possibly fuzzy) colouring of a torus moved by a multiplicatively equivariant twist — a much larger class than LD(p,s): infinite depth, valuation-dependent twists, several primes. For all of them the paper's bounds (0.23857 on every torus, conditional exclusion for torsion d) hold verbatim.
- *What does not reduce to B₂.* Fibre-varying colourings (the colouring itself, not only its position, depends on the clock). Their two-twist shadow P₂ is solvable with five colours, so the 0.2386 bound does **not** transfer by the existing argument. Their full constraint systems were UNSAT in every exact search; LD*(3,1) is B₂ on 𝕋 × ℤ/3 and its single-colour optimum matches ⌊N/6⌋.
- *Not covered at all.* Kronecker shadows that are not organised by a multiplicative action (§3.4, §7).
- *Effect on the paper.* No claim of the paper is contradicted: its bounds are stated for "families of the same shape". The new information is (i) a reduction of the Model Question to Kronecker factors (strengthens the framing), (ii) the warning that "two twists suffice" holds for translate families only.

---

## 1. Setting

Ω = ℤ_p × (ℤ/5)^ℤ, σ(a, X) = (a+1, (X_{h+1})_h), ν a σ-invariant law with Haar a-marginal. Composition of the dilation
axioms (`dp_axiom.md` Lemma 1.1, Cor. 1.2; colour shifts are irrelevant for monochromatic events, so (R) is not used):

  (1.1) P_ν(a ∈ p^{v_p(m)}ℤ_p, X_0 = X_m = X_{2m}) = p^{−v_p(m)} P_ν(run)  for every m ≥ 1,

which needs (D_q) for every prime q | m, and (D_p) if p | m.

**Ergodic decomposition (PROVED, standard).** ν = ∫ μ dκ(μ) with μ σ-ergodic. The a-marginal of each μ is a
(+1)-invariant probability on ℤ_p, hence Haar (the odometer is uniquely ergodic). Consequently, for any bounded G,
E_ν[G | a] = ∫ E_μ[G | a] dκ(μ) a.s. The axioms (D), (R), (U) need not hold on components; positive quantities such as
(1.1) pass to κ-a.e. component when they vanish.

**Kronecker model of a component.** For ergodic μ let 𝒵 be its Kronecker factor and (Z, β) its rotation model:
Z compact metrizable abelian, generated by β, ζ : Ω → Z with ζ∘σ = ζ + β. Each character of ℤ_p evaluated at a is an
eigenfunction, so (after translating ζ) a = π(ζ) for a continuous surjective homomorphism π : Z → ℤ_p with π(β) = 1.
Put Z_v := π⁻¹(p^vℤ_p) (open subgroup of index p^v), K₀ := ker π, and f_j := E_μ(1[X_0 = j] | 𝒵), viewed on Z; Σ_j f_j = 1.

**Fact 1.1.** cl⟨p^{v+1}β⟩ = Z_{v+1}. *Proof.* Z = ⋃_{i<L}(iβ + cl⟨Lβ⟩) for L = p^{v+1} (a closed set containing the dense
orbit), so [Z : cl⟨Lβ⟩] ≤ L = [Z : Z_{v+1}], and cl⟨Lβ⟩ ⊂ Z_{v+1}. ∎

## 2. Lemma U: (U) forces fibre balance on components (PROVED)

**Lemma U.** Assume (S) and (U). For κ-a.e. ergodic component μ: μ(X_0 = j | a) = 1/5 a.s., for every j.

*Proof.*
1. Fix i, j, r₀ ∈ ℤ∖{0}, v with p^{v+1} ∤ r₀, L = p^{v+1}. By (U), E_ν[1_i(X_0)1_j(X_r) | a] = 1/25 for every r = r₀ + Lt, t ≥ 0.
2. On an ergodic μ, the σ^L-invariant σ-algebra is σ(a mod L): it has at most L atoms (its indicator functions are
   combinations of eigenfunctions with eigenvalues in μ_L, each eigenspace being one-dimensional), and a mod L already
   gives L atoms. By the mean ergodic theorem for σ^L,
   (1/T)Σ_{t<T} 1_j(X_{r₀+Lt}) → E_μ[1_j(X_{r₀}) | a mod L] = G^μ_{j,L}(a + r₀) in L²(μ),
   where G^μ_{j,L}(b) := μ(X_0 = j | a ≡ b mod L).
3. Write g^μ_i(x) := μ(X_0 = i | a = x). Averaging step 1 over t and using §1: ∫ g^μ_i(x) G^μ_{j,L}(x + r₀) dκ(μ) = 1/25 for a.e. x.
4. v → ∞: G^μ_{j,L} → g^μ_j a.e. (martingale convergence on ℤ_p); dominated convergence gives ∫ g^μ_i(x) g^μ_j(x+r₀) dκ = 1/25 a.e.
5. r₀ = p^n → 0 in ℤ_p: translation is continuous in L¹(ℤ_p), so ∫ g^μ_i(x) g^μ_j(x) dκ(μ) = 1/25 for a.e. x.
6. Fix such x. The random vector Y = (g^μ_c(x))_c (μ ~ κ) has Σ_c Y_c = 1 and E[Y_iY_j] = 1/25 for all i, j. Then
   E[Y_i] = Σ_j E[Y_iY_j] = 1/5, so Cov(Y_i, Y_j) = 0 for all i, j; in particular Var(Y_i) = 0. ∎

So on a.e. component every colour has density 1/5 in every clock fibre: E_μ(f_j | π) = 1/5. This is the only
component-level trace of (U) used below; (U) itself is a mixture statement and does not pass to components.

## 3. Theorem K: runs are determined by the Kronecker factor (PROVED)

**Theorem K.** Assume (S), (D_q) for every prime q ≠ p and (D_p). For every v ≥ 0 and r ∈ ℕ with p ∤ r,

  P_ν(X_0 = X_1 = X_2) = p^{2v+1} ∫ Σ_j ∫_{Z_v} ∫_{π⁻¹(rp^v + p^{v+1}ℤ_p)} f_j(z) f_j(z+t) f_j(z+2t) dt dz dκ(μ),

with Haar probability on Z_μ (the inner objects Z, π, f depend on μ). For v = 0 only (S) and the (D_q), q ≠ p, are used.
The formula holds verbatim if (Z, β, f) is computed in any ergodic extension of the component (any joining in which
(a, X) is a factor), with f = E(1[X_0=j] | Kronecker factor of the extension).

*Proof.*
1. m_t := p^v(r + pt), t ≥ 0, has v_p(m_t) = v. With g₀ := 1_{p^vℤ_p}(a)1_j(X_0), g₁ = g₂ := 1_j(X_0), (1.1) gives
   Σ_j ∫ g₀ · g₁∘σ^{m_t} · g₂∘σ^{2m_t} dν = p^{−v}P(run) for **every** t. So the Cesàro mean in t equals p^{−v}P(run).
2. Decompose ν = ∫μ dκ; by dominated convergence it suffices to compute the Cesàro limit on each ergodic μ.
3. *Characteristic factor.* Put S := σ^L, L = p^{v+1}, m₀ = rp^v, g′₁ = g₁∘σ^{m₀}, g′₂ = g₂∘σ^{2m₀}; the mean is
   (1/T)Σ_t ∫ g₀ · S^t g′₁ · S^{2t} g′₂ dμ. S has finitely many ergodic components (atoms of σ(a mod L), step 2 of
   Lemma U). On each, Furstenberg's theorem (the Kronecker factor is characteristic for 3-term averages of an ergodic
   transformation) applies. Every eigenfunction h of S on such an atom lies in the span of σ-eigenfunctions:
   span{h, σh, …, σ^{L−1}h} is finite-dimensional and σ-invariant, so σ diagonalises on it. Hence the Kronecker factor of
   each S-component is contained in 𝒵, and replacing g₁, g₂ by E(·|𝒵) does not change the limit (the difference
   g − E(g|𝒵) has zero projection onto any sub-σ-algebra of 𝒵). The limit is then 𝒵-measurable after integrating
   against g₀, so g₀ may be replaced by E(g₀|𝒵) = 1_{Z_v}(z) f_j(z) as well.
4. *Rotation.* On (Z, β) the averages of ∫ F₀(z) F₁(z + m₀β + tLβ) F₂(z + 2m₀β + 2tLβ) dz converge to the integral
   over h ∈ cl⟨Lβ⟩ = Z_{v+1} (Fact 1.1; tLβ equidistributes in the monothetic group Z_{v+1}). The trilinear form is
   L²-continuous in F₁, F₂ uniformly in the shift, so L^∞ functions are handled by approximation with continuous ones.
5. m₀β + Z_{v+1} = π⁻¹(rp^v + p^{v+1}ℤ_p), a coset of Haar measure p^{−v−1}. Collecting: p^{−v}P(run) =
   p^{v+1}∫Σ_j∫_{Z_v}∫_{coset} f_j f_j f_j. ∎
6. *Extensions.* Steps 3–5 only use that (a, X) is a factor of the ergodic system in which the Kronecker factor is
   taken, and that Kronecker factors of extensions contain those of factors. ∎

**3.1 Why (D) is essential (PROVED, example).** The Kronecker factor is characteristic for averages over the step, not
for a fixed step. The stationary Markov chain on ℤ/5 that moves to a uniformly chosen *different* colour has no
runs: P(X_0=X_m=X_{2m}) = (1/5 + (4/5)(−1/4)^m)², which is 0 at m = 1 and tends to 1/25 (the value its trivial
Kronecker factor predicts for averages over m). It violates (D_2): (1.1) would force P(X_0=X_2=X_4) = P(run) = 0, but the
value is (1/4)² = 1/16. Theorem K uses (D) exactly once, in step 1, to replace the fixed step 1 by all steps m_t at once.

**3.2 Consequences (PROVED).**
- **K1 (equivalence).** Given (S) and (D): run-free ⇔ for κ-a.e. μ and every j, f_j(z) f_j(z+t) f_j(z+2t) = 0 for a.e.
  (z, t) with π(t) ∈ 1 + pℤ_p. Then automatically, by the formula for all (v, r), the same holds on the set
  {(z, t) : v_p(π z) ≥ v_p(π t)} — the "aligned" 3-APs. (`padic.md` Fact 3(b) is the clock shadow of this.)
- **K2 (weak mixing over the clock).** If 𝒵 = σ(a) on a set of components of κ-mass w, then by Lemma U f_j ≡ 1/5 there,
  and these components contribute w · p · 5 · 5^{−3} · p^{−1} = w/25. If w = 1, **P(run) = 1/25** exactly — the Chowla value.
  In particular a counterexample needs, on a positive-mass set of components, a Kronecker factor strictly larger than the clock.
- **K3 (shadow invariance).** Two processes satisfying (S) and (D) whose component Kronecker shadows (Z, β, π, f) have the
  same distribution under κ have the same P(run). E.g. noise that is independent of the Bohr data and weakly mixing can be
  replaced by independent per-site noise without changing P(run), provided both processes satisfy (D).
- **Irrelevant components.** Nilsystem factors (2-step and higher), weakly mixing components, and relatively weakly mixing
  compact or finite-state extensions influence P(run) only through f = E(colour | 𝒵). A minimal rotation of a compact group
  is abelian (an ergodic rotation by h makes ⟨h⟩ dense), so "non-abelian rotations" are abelian rotations on components.

**3.3 Numerical check of the normalisation (`kformula_check.py`).** LD(5,1), random C ∈ (1/30)ℤ, arcs: step-1
E N = 0.04097 (exact over a mod 5⁶); the right-hand side of Theorem K by Monte Carlo (4·10⁴ samples) gives 0.04132,
0.04097, 0.04096, 0.04093, 0.04116 for (v, r) = (0,1), (0,2), (1,1), (1,3), (2,4) (standard error ≈ 3·10⁻⁴).

**3.4 Problem S (the Kronecker shadow problem; OPEN).** By K1 and Lemma U, a run-free process with all axioms yields,
on a.e. component: a compact monothetic Z = cl⟨β⟩, a continuous surjection π : Z → ℤ_p with π(β) = 1, and a fuzzy
5-colouring f with E(f_j | π) = 1/5, such that f_j(z)f_j(z+t)f_j(z+2t) = 0 a.e. on {v_p(πz) ≥ v_p(πt)} for all j.
Choosing a continuous section s of π (it exists since ℤ_p is zero-dimensional) writes this as a family of fibre
colourings F_x of K₀ (x ∈ ℤ_p) with three-fibre constraints at twist s(x) − 2s(x+y) + s(x+2y) whenever v(x) ≥ v(y).
- Problem S *without* further structure is not scale-invariant: (D) acts on laws, and we do **not** know that the shadow of
  a process satisfying (D) is again dilation-equivariant (the dilated system only sees a factor of 𝒵).
- Fibres that are locally constant at x = 0 are impossible: v(y) ≥ v(x) large then gives three nearby fibres and Roth's
  theorem. So the fibre map must be self-similar at 0, as in `dp_axiom.md` Theorem 2 and the paper's remark (i).
- The natural self-similar fibre maps — F_x depending on (ℓ(x) mod p^s, v_p(x) mod m) — are exactly the shadows of the
  processes LD*(p, s, m) of §5, so the searches of §5.5 are searches inside Problem S.

## 4. Multiplicatively equivariant Bohr models: reduction to B₂ (PROVED)

**Definition (class 𝓜).** (W, P) a standard probability space; τ a measurable, measure-preserving action of the
multiplicative monoid ℤ_p∖{0} = p^ℕ × ℤ_p^× on W, i.e. τ_{p^v y} = S^v ρ_y with ρ a measurable action of the compact
group ℤ_p^× and S a (not necessarily invertible) measure-preserving map commuting with ρ. K a torus, c : K → ℤ/5 a
balanced colouring, F : W → K measurable. With θ, α Haar on K, a Haar on ℤ_p, ω ~ P, U uniform, all independent:

  X_n = c(θ + nα + F(τ_{a+n} ω)) + U.

Examples: LD(p, s) (W = (ℤ/p^s)^×, ρ_y = multiplication by ℓ(y), S = id); infinite depth (W = ℤ_p^×, F arbitrary measurable);
valuation-dependent twists (W = ℤ_p^× × Y, S = id × R for any measure-preserving R of Y, e.g. F(w, y) = C(w) + y with R a
rotation gives φ(p^v y′) = C(uℓ(y′)) + y + vγ); random mixtures of all of these.

**Proposition 4.1.** Every member of 𝓜 satisfies (S), (D_q) for all q ≠ p, (D_p), (R), (U).
*Proof.* (S): (θ, a) ↦ (θ+α, a+1). (D_q): X_{qh} = c(θ + h(qα) + F(τ_{a/q+h}(ρ_q ω))) + U, since τ_{qx} = τ_x τ_q, and
(a/q, θ, qα, ρ_qω, U) has the law of (a, θ, α, ω, U). (D_p): on a ∈ pℤ_p the same with Sω and a/p. (U): given (a, ω), θ
and θ + rα are independent Haar. (R): U. ∎

**Theorem M.** Let X ∈ 𝓜 with p odd. If X is run-free then, for P-a.e. ω, d(ω) := F(ρ_2ω) − F(ω) satisfies
d(ω), 2d(ω) ∈ B_c. In particular d(ω) ≠ 0 and every colour class E_j is admissible for the two twists {d(ω), 2d(ω)}:
the model is a solution of Problem B₂ on K (`ld_families.md` §2).

*Proof.* By `dp_axiom.md` (3.1), P(run | a = x, ω) = N_c(G(x, ω)), G(x, ω) := F(τ_xω) − 2F(τ_{x+1}ω) + F(τ_{x+2}ω), so
run-free ⇔ G ∈ B_c a.e. (B_c is closed and misses a neighbourhood of 0, `dp_axiom.md` §3). Take x = p^v y, y a unit, v ≥ 1;
then x+1, x+2 are units and G = F(S^vρ_yω) − 2F(ρ_{1+p^vy}ω) + F(ρ_{2+p^vy}ω).
1. *Continuity.* g ↦ F∘ρ_g is continuous from ℤ_p^× into L⁰(W; K) (Koopman representations of measurable actions of
   compact metrizable groups are strongly continuous; approximate F by simple functions). Hence
   sup_y ∫ dist(F(ρ_{1+p^vy}ω), F(ω)) dP → 0 and likewise with ρ_2 as v → ∞.
2. *Uniformity in v.* Since S commutes with ρ and preserves P, ∫ dist(F(S^vρ_yω), F(S^vω)) dP = ∫ dist(F(ρ_yω), F(ω)) dP,
   which is small for y ∈ 1 + p^tℤ_p, t large, uniformly in v.
3. *Recurrence.* Let Ψ(ω) := (F(ω), F(ρ_2ω)) and suppose A := {ω : dist(d(ω), B_c) > 10ε} has positive measure. Partition K²
   into finitely many Borel cells of diameter < ε; some cell Q has B := A ∩ Ψ⁻¹(Q) of measure η > 0. By the mean ergodic
   theorem for the isometry h ↦ h∘S (valid for non-invertible S), (1/V)Σ_{v<V} P(B ∩ S^{−v}B) → ‖E(1_B | ℐ_S)‖² ≥ η², so
   P(B ∩ S^{−v}B) ≥ η²/2 for infinitely many v. On B ∩ S^{−v}B, dist(F(S^vω), F(ω)) < ε, and
   dist(F(ρ_2 S^vω), F(ρ_2ω)) < ε.
4. Choose t by step 2 and then v by steps 1 and 3 so that the exceptional sets of steps 1–2 (threshold ε) have measure
   < η²/8 on (1 + p^tℤ_p) × W. On the remaining set of positive measure of (y, ω) with ω ∈ B ∩ S^{−v}B,
   G(p^v y, ω) − d(ω) = [F(S^vρ_yω) − F(ω)] − 2[F(ρ_{1+p^vy}ω) − F(ω)] + [F(ρ_{2+p^vy}ω) − F(ρ_2ω)] has size < 5ε,
   so G ∉ B_c on a set of positive measure of (x, ω) — a contradiction. Hence d(ω) ∈ B_c a.e. (ε → 0 along a sequence, B_c closed).
5. For 2d take y ∈ 2(1 + p^tℤ_p): F(S^vρ_yω) ≈ F(ρ_2S^vω) ≈ F(ρ_2ω), so G ≈ 2F(ρ_2ω) − 2F(ω) = 2d(ω). ∎

**Corollary 4.2 (bounds transfer; PROVED).** For every run-free X ∈ 𝓜 (p odd) and every colour class E:
m(E) ≤ σ₁ ≤ 0.23857 on every torus K = 𝕋^D (`torus_d2.md` Thm D′, `freiman_circle.md` Thm 4.2), m(E ∩ (E+½)) ≥ 0.1189 on 𝕋,
m(E) ≤ 1/4 and m(E + K[2]) ≤ 3/10 on every torus; under (Z) no member is run-free if d(ω) is torsion on a set of ω of
positive measure (`torus_d2.md` Cor. D3, applied at one good ω); with non-torsion d this needs σ₁ < 1/5 (`cov_limit.md`). These are exactly the statements known for
LD(p, s); the proof used only {d, 2d}.

**Corollary 4.3 (noise; PROVED).** Let X_n = Γ(θ + nα + F(τ_{a+n}ω), ξ_n) with (ξ_n) stationary, weakly mixing, independent of
(θ, α, a, ω, U) and such that X satisfies (S) and (D) (e.g. ξ i.i.d.). Put f_j(z) := P(Γ(z, ξ_0) = j). Then by Theorem K
(applied in the product extension, whose component Kronecker factor is that of the Bohr part) and K3, P(run) equals that of
the process with conditionally independent colours, E[N_f(G)]. If it is 0, the supports S_j := {f_j > 0} cover K and are
admissible at {d, 2d}; one has m(S_j) ≥ 1/5, so σ(K, d) ≥ 1/5, and the same bounds and conditional exclusions apply.

**Remark 4.4 (p = 2).** If S = id, runs always occur (`dp_axiom.md` §7 argument: x = 2y′, y′ ≈ −1, gives twists → 0).
For p = 2 with S ≠ id the analogous triple gives the twist F(Sω′) − F(ω′); Theorem M's argument does not apply. OPEN.

## 5. Fibre-varying colourings: where the B₂ reduction stops

**Definition (class 𝓜*).** As 𝓜, but the colouring varies with the parameter: c : W × K → ℤ/5 measurable with every
c_ω := c(ω, ·) balanced, and X_n = c_{τ_{a+n}ω}(θ + nα) + U. **LD*(p, s, m)**: W = (ℤ/p^s)^× × ℤ/m, the parameter of
position n is (uℓ(a+n), v_p(a+n) + ρ mod m) with u, ρ uniform; m = 1 is written LD*(p, s). LD(p, s) is the special case
c_{(w, ·)} = c(· + C(w)).

**Proposition 5.1 (PROVED).** Members of 𝓜* satisfy all axioms (proof of Prop. 4.1; for LD*(p,s,m), (D_p) shifts ρ by 1).
Balance of every c_ω is necessary: by Lemma U, μ(X_0 = j | a) = m(c_{τ_aω}⁻¹(j)) must be 1/5. The run probability given (a, ω)
is N(c_{τ_aω}, c_{τ_{a+1}ω}, c_{τ_{a+2}ω}), so LD*(p,s,m) is run-free iff N(c_{w₁}, c_{w₂}, c_{w₃}) = 0 for every parameter
triple (w₁, w₂, w₃) occurring with positive probability (`ld_families.md` Prop. 1.1, with valuation classes added).

**Theorem M* (PROVED).** Let X ∈ 𝓜*, p odd, run-free, and write C_y := c_{ρ_yω}. For P-a.e. ω and all y ∈ ℤ_p^×:

  N(C_y, C_1, C_2) = N(C_{−1}, C_y, C_1) = N(C_{−2}, C_{−1}, C_y) = 0,

and the same with ω replaced by ρ_zω. *Proof.* As Theorem M, with N continuous in L¹ (|ΔN| ≤ Σ_i ‖c^i − c′^i‖_{L¹}) in place of
N_c, triples of type B₀, B₁, B₂ (`ld_families.md` Prop. 1.1: p^v divides x, x+1, x+2 respectively), and Ψ(ω) := (c_ω, c_{ρ_2ω},
c_{ρ_yω}) for recurrence; S commutes with ρ_y. ∎

With y ∈ {1, 2} the first family is **Problem P₂(C₁, C₂)**: for every colour j, with A = C₁⁻¹(j), B = C₂⁻¹(j), there is no
x + w = 2y with y ∈ A and {x, w} of types {A, B} or {B, B}. For translates (C₂ = C₁(· + d)) P₂ is exactly B₂ at {d, 2d}.
The second family with y = ±1 gives the "e-patterns" (endpoints one in each of C_{−1}, C₁, midpoint in either).

**Proposition 5.2 (P₂ is solvable with five colours; PROVED).** On 𝕋 let c(x) = ⌊5{2x}⌋ and c′(x) = 2⌊5{x}⌋ − 2 mod 5. Both are
balanced and every colour satisfies P₂.
*Proof.* A_j = c⁻¹(j) = [j/10, (j+1)/10) ∪ [j/10 + ½, (j+1)/10 + ½), so 2·A_j = [2j/10, (2j+2)/10). B_j = c′⁻¹(j) =
[(6j+2)/10, (6j+4)/10). Then A_j + B_j = [(7j+2)/10, (7j+5)/10) ∪ [(7j+7)/10, (7j+10)/10), whose complement
[7j/10, (7j+2)/10) ∪ [(7j+5)/10, (7j+7)/10) contains 2·A_j (first piece for j even, second for j odd); and B_j + B_j =
[(2j+4)/10, (2j+8)/10) misses 2·A_j. By Lemma 1 of `problem_b.md` (density points; boundaries are null), (A_j+B_j) ∩ 2·A_j and
(B_j+B_j) ∩ 2·A_j being null is exactly P₂. ∎
The SAT search (`ldstar_sat.py --pats 112,212`) finds such colourings at N = 10, 20, 30, 40; `pairp2` finds the single-colour
optimum max min(|A|, |B|) = ⌊N/5⌋ for 10 ≤ N ≤ 34, i.e. the Kneser bound below is attained at 1/5 by ½-periodic A.

**Consequence.** For 𝓜* the analogue of `ld_families.md` Corollary 2 ("two twists suffice") is **false**: the two {d, 2d}-type
patterns admit five-colour solutions, so any exclusion of 𝓜* must use the e-patterns (or the type-A and finite-valuation
patterns). In particular the bound 0.2386 does not transfer to 𝓜* by the existing argument.

**Proposition 5.3 (LD*(3,1) is B₂ on 𝕋^D × ℤ/3; PROVED).** For p = 3, s = 1 the occurring triples are all six non-constant
words in {1, 2}³ (`dp_axiom.md` §7 table, with u). For a colour j put Ẽ_j := A_j × {1} ∪ B_j × {2} ⊂ G := K × ℤ/3, where
A_j = c₁⁻¹(j), B_j = c₂⁻¹(j). For e ∈ {1,2}³, e₁ + e₃ − 2e₂ ≡ 0 (mod 3) iff e is constant. Hence LD*(3,1) is run-free iff
every Ẽ_j is admissible in G at the twists {(0,1), (0,2)} = {d, 2d}, d = (0,1). The classes Ẽ_j partition K × {1,2}.

**Proposition 5.4 (Kneser bound for LD*(3,1); PROVED).** Let K be compact connected abelian, and (A, B) a colour of a run-free
LD*(3,1) with α = m(A), β = m(B). Then A + B, 2·A, 2·B are pairwise essentially disjoint, so 2(α + β) ≤ 1, i.e. mean fibre
density ≤ 1/4. On K = 𝕋: (α + β) + (2α − o_A) + (2β − o_B) ≤ 1 with o_A = m(A ∩ (A+½)); so a balanced solution needs
o_A + o_B ≥ 1/5 for each colour, and without ½-periodicity (α + β)/2 ≤ 1/6.
*Proof.* The pattern (A, A, B) (midpoint in A, endpoints in A and B) gives (A+B) ∩ 2·A = ∅, and (A, B, B) (midpoint in B,
endpoints in A and B) gives (A+B) ∩ 2·B = ∅ (both essentially); (B, A, B) with x = w
gives A ∩ (B + K[2]) null, hence 2·A ∩ 2·B null. Raikov–Macbeath (Kneser) on connected K: m(A+B) ≥ min(1, α+β); and
m(2·A) = m(A + K[2]) (`problem_b.md` §2). ∎

### 5.5 Exact searches (NUMERICAL)

Cells of ℤ/N₁ × ℤ/N₂ with the exact slack criterion (three cells carry a solution of x + w = 2y iff i + k − 2j ∈ {−1,0,1}^D), so
**every SAT witness is a genuine measurable colouring** and UNSAT excludes all cell colourings at that resolution (not all
measurable colourings). Balance of every c_w is imposed (Prop. 5.1). Each SAT witness is re-checked by direct enumeration.
Sanity: LD*(3,1) with **6** colours is SAT at N = 12, 30 (e.g. the LD(3,1) arcs).

| family | patterns | grids | result |
|---|---|---|---|
| P₂ (two patterns only) | 2 | N = 10, 20, 30, 40 | **SAT** (Prop. 5.2) |
| LD*(3,1) | 6 | every N ∈ {10, 15, …, 60, 70, 80} | UNSAT |
| LD*(3,1), 2-D | 6 | 5×10, 6×10, 10×10, 12×10, 10×15 (10×20: time limit, no result) | UNSAT |
| LD*(3,1,m), m = 2, 3 | 36, 90 | N = 10, 20, 30, 40 | UNSAT |
| LD*(5,1) | 44 | N = 10, 20, 30, 40 | UNSAT |
| LD*(7,1) | 114 | N = 10, 20, 30 | UNSAT |
| LD*(3,2) | 144 | N = 10, 20, 30, 40 | UNSAT |
| LD*(5,2) | 2360 | N = 10, 15 | UNSAT |

Single colour (`pairp2`, branch and bound, witnesses verified): for LD*(3,1), max min(|A|, |B|) = ⌊N/6⌋ for every 6 ≤ N ≤ 94
(the same value as α₂(N) for B₂ in `ld_families.md` §4.1; the optimum is the LD(3,1) arc pair A = [0, N/6), B = A + N/3); for
P₂ the sup ratio is 1/5, attained at N divisible by 10 (maxmin = ⌊N/5⌋ when 10 | N; smaller otherwise, e.g. 2 at N = 15; 10 ≤ N ≤ 34, `RESULTS_p2_maxmin.txt`). So the e-patterns cut the single-colour optimum from 1/5 to 1/6 in every case computed.

**HEURISTIC.** LD*(3,1) appears exactly as constrained as LD(3,1): its single-colour optimum is attained by translates. A
"Conjecture B for pairs" (mean fibre density ≤ 1/6 under the six patterns) would exclude it; it is not implied by any
result in this repository.

### 5.6 Follow-up (2026-12-10)

Three refereed notes on one LD*(3,1) colour pair; summary and labels in `ld_star_pairs/README.md`. Main results:
- **Effective bound below 1/4 (PROVED, via Grynkiewicz arXiv:2402.15028 Thm 3.3 + a pair finishing lemma in ℤ/p):** every
  pattern-free pair has min(α, β) ≤ 0.24449; each LD*(3,1) colour has o_A + o_B ≥ 0.2237 (Prop. 5.4 gave 1/5).
- **Half-period cores (PROVED):** o_A ≥ 1/10 and o_B ≥ 1/10 separately for each colour, and q₁ + q₂ > 1 strictly.
- **Transfer (PROVED):** A ∩ (B − t) is a Problem B set at {±t, ±2t}.
- **Barrier (PROVED):** one pair contains Problem B ((E, E+d) admissible iff E is Problem B at ±d, ±2d), so a bound < 1/5 for
  a single pair would prove σ₁ < 1/5. Excluding LD*(3,1) needs the 5-colour partition; it remains open.
- **NUMERICAL:** any three of the four pattern classes already force 1/6 and 5-colour UNSAT; any two do not.

## 6. Several primes, multi-place labellings, other structures

**Proposition 6.1 (hidden q-adic LD clock violates (D_q); PROVED for s_q = 1).** Let X_n = c(θ + nα + C(u′ℓ_q(b+n))) with b Haar on
ℤ_q independent of the visible clock a (q ≠ p), C : (ℤ/q)^× → K. If q ∤ b (probability 1 − 1/q) the unit parts of b, b+q, b+2q
agree mod q, so the twist at step q is 0 there and P(X_0 = X_q = X_{2q}) ≥ (1 − 1/q) N_c(0) > 0. (D_q) together with (1.1) forces
this to equal P(run); so a run-free process of this form violates (D_q). For s_q ≥ 2 we did not analyse the general case.

So the single-prime Model Question does not contain processes with LD-type structure at a second prime. Since `paper` §5
(FLR Cor. 2.3) only gives an odometer at *at least one* prime, the natural model for a counterexample with spectrum at a set P
of primes is:

**Question Q_P.** As `q:model`, with clock a ∈ ℤ_P := ∏_{p∈P} ℤ_p, (D_p) conditional on a_p ∈ pℤ_p for p ∈ P, (D_q)
unconditional for q ∉ P.

**Theorem 6.2 (LD_P families reduce to B₂; PROVED).** Let P contain at least one odd prime, U = ∏_{p∈P}(ℤ/p^{s_p})^×, C : U → K,
X_n = c(θ + nα + C(u·ℓ_P(a+n))) + U′, ℓ_P = (ℓ_p mod p^{s_p})_p. Then all axioms of Q_P hold, and if X is run-free then
d_u, 2d_u ∈ B_c with d_u = C(uε) − C(u), where ε has entry 2 at odd p ∈ P and entry 1 at p = 2.
*Proof.* Axioms: as Prop. 4.1, with ℓ_p(qy) = qℓ_p(y) for every p ∈ P. Twists: the components a_p are independent, so a joint
triple occurs with positive probability whenever each component does. At odd p take x ≡ 0 mod p^v, v ≥ s_p, with unit part
y_p ∈ {1, 2} (the triple (y_p, 1, 2)); at p = 2 (if 2 ∈ P) take the triple (−1, −1, −1), which occurs (`dp_axiom.md` §7). With all
y_p = 1, resp. all = 2, and scaling by u, the twist is C(wε) − C(w), resp. twice that, where w = u·η and η has entry −1 at 2
and 1 elsewhere; as u ranges over U so does w. ∎

Theorem K holds for Q_P with (1.1) replaced by P(a ∈ Ω_m, X_0 = X_m = X_{2m}) = ∏_{p∈P} p^{−v_p(m)} P(run) and the step
progression m_t = M(r + (∏_{p∈P} p) t); Theorems M, M* extend with the monoid ℤ_P∖{zero divisors}. (Sketch; the proofs are
unchanged.) If P = {2}, LD_P has runs.

**6.3 Labellings reading the clock at two places (NUMERICAL, `multiplace.py`).** φ(x) = C(uℓ(x)) + D·[ℓ(x) = ℓ(x+1)], p = 3,
s = 1, C(1) = 0, C(2) = 1/3, arcs: P(X_0=X_1=X_2) vs P(X_0=X_2=X_4) = 0.00556 vs 0.00556 (D = 0: LD(3,1), the value 1/180), 0.03445
vs 0.02484 (D = 1/7), 0.04992 vs 0.03665 (D = 1/4). By (1.1) these must agree under (D_2), so such labellings violate (D_2). The
reason is general (HEURISTIC): (D_q) requires φ(qx) to be a re-parametrisation of φ(x), which holds for functions of the unit
part and valuation (class 𝓜) but not for functions of ℓ at x+1. Sliding-block labellings are therefore outside the Question.

**6.4 Skew products and finite extensions.** A skew product θ_{n+1} = θ_n + α + κ(a+n) over the odometer is the Bohr model with
φ(a+n) = Σ_{i<n} κ(a+i) (`dp_axiom.md` class 𝓑); it lies in 𝓜 iff the cocycle is multiplicatively equivariant, and otherwise is
constrained by `dp_axiom.md` Theorems 1–3. Finite-state or compact extensions of any of the above enter through f only (Theorem K).

## 7. What is not covered, and open problems

1. **Does the Kronecker shadow inherit (D)?** If, for every process with the axioms, the shadow process (a, conditionally independent
   colours with law f(ζ + nβ)) again satisfied (D_q), (D_p) and its fibre map were organised by a multiplicative action, every
   counterexample would lie in 𝓜* (with fuzzy colourings). We could not prove this: Dil_q only sees the factor Dil_q⁻¹(𝒵) ⊂ 𝒵, and
   f∘Dil_q = E(f | Dil_q⁻¹𝒵).
2. **Problem S in general** (§3.4): fuzzy, fibre-balanced colourings of compact monothetic groups with the aligned-3AP condition, with
   no equivariance. Its five-colour solvability is open; it contains B₂ (via 𝓜) and the LD* systems.
3. **𝓜* with five colours.** Proved: P₂ alone is solvable, the Kneser bound 1/4 holds for LD*(3,1). Open: an unconditional bound below
   1/4 for LD*(3,1) (a pair analogue of `freiman_circle.md` Thm 4.2) and a proof that the full pattern systems of Theorem M* force
   σ < 1/5. Numerically, all LD* searched are UNSAT.
4. **p = 2 with valuation-dependent twists** (Remark 4.4).
5. **Non-torus K₀.** Theorem M gives B₂ on whatever compact connected K carries the colouring; the 0.2386 bound is proved on tori
   only (`torus_d2.md` scope); on solenoids/limit groups see `cov_limit.md`.

## Scripts

| file | purpose |
|---|---|
| `scripts/non_ld/ldstar_sat.py` | SAT (python-sat, CaDiCaL) for LD*(p,s,m) and for arbitrary pattern sets (`--pats`), 1-D and 2-D cells with slack; re-checks witnesses |
| `scripts/non_ld/run_ldstar.sh` | reproduces `RESULTS_ldstar_{1,2,3}.txt` (`run_ldstar.sh 1|2|3`; needs python-sat) |
| `search/src/bin/pairp2.rs` | branch and bound for single-colour pairs (P₂ / LD*(3,1)) and balanced pair colourings; `RESULTS_sym_maxmin.txt` |
| `scripts/non_ld/kformula_check.py` | normalisation check of Theorem K on LD(5,1) |
| `scripts/non_ld/multiplace.py` | (D_2) violation for a two-place labelling |
| `scripts/non_ld/twist.py` | copy of `scripts/ld_families/twist.py` (law of the unit-part triple) |
