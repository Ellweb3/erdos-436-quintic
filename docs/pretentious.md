# The pretentious case: labelings close to a character have runs

Setting: k odd (for Q = 1, i.e. ψ trivial, any k ≥ 2 works, since ψ(−1) = 0 is then automatic), f : ℕ → Z/k completely additive (f(ab) = f(a) + f(b)), g = e(f/k).

**Theorem.** Assume:
- Q ≥ 1 and ψ : (Z/Q)ˣ → Z/k is a homomorphism (ψ trivial when Q = 1);
- B is a set of primes, with p ∤ Q for p ∈ B, and Σ_{p∈B} 1/p < ∞;
- f(p) = ψ(p mod Q) for every prime p ∤ Q with p ∉ B.

Then the set of n with f(n) = f(n+1) = f(n+2) = 0 has positive lower density.

Special cases:
- Q = 1, B finite: almost all primes have label 0.
- B = ∅: this is `run_of_character_labeling` in `lean/Erdos436.lean`, with witness Q^k − 1.

**Why this is the whole pretentious case.** For g taking values in μ_k, the statement "g pretends to be χ", i.e. Σ_p (1 − Re g(p)χ̄(p))/p < ∞, is equivalent to Σ_{g(p)≠χ(p)} 1/p < ∞. This holds because the nonzero values of 1 − Re ζ over ζ ∈ μ_k·μ_ord(χ) are bounded below. It also forces χ^k to be principal: otherwise a positive proportion of primes have χ(p) ∉ μ_k, and their reciprocals diverge. So χ, restricted to primes not dividing its modulus, is a homomorphism ψ into μ_k, and the theorem applies. The twisted case χ(n)n^{it} with t ≠ 0 is not treated here.

## Proof

Let R be the product of the primes in {2, 3} that do not divide Q, and set C = (QR)^k. Look for runs of the form

n = C·t − 1, n + 1 = C·t, n + 2 = C·t + 1,

where t is subject to the conditions below.

**Conditions on t.**
1. t ≡ 1 mod Q.
2. gcd(t, R) = 1.
3. No p ∈ B divides t(Ct − 1)(Ct + 1).

**Why these give f = 0 at all three points.**
- *n + 1.* f(n+1) = k·f(QR) + f(t) = f(t).
  - Every prime factor p of t satisfies p ∤ Q (condition 1) and p ∉ B (condition 3), so f(p) = ψ(p).
  - Hence f(t) = ψ(t mod Q) = ψ(1) = 0.
- *n and n + 2.* Ct ± 1 ≡ ±1 mod Q, so they are coprime to Q. By condition 3 they have no prime factor in B, so f(Ct ± 1) = ψ(±1).
  - ψ(1) = 0.
  - ψ(−1) = 0: 2ψ(−1) = ψ(1) = 0, and 2 is invertible mod the odd number k.

**There are many such t.**
- *Small primes of B.*
  - Primes p ∈ B with p ∈ {2, 3}: then p ∤ Q, so p | R. Hence p | C, Ct ± 1 are prime to p, and condition 2 keeps p ∤ t.
  - Primes p ∈ B with p ≥ 5: then p ∤ QR. Condition 3 at p forbids at most 3 residue classes of t mod p: 0, C⁻¹ and −C⁻¹. That leaves p − 3 ≥ 2 classes.
- *Choosing the cut-off y.* Fix y so large that 3·Σ_{p∈B, p>y} 1/p < 1/2. Let P be the product of the primes in B with 5 ≤ p ≤ y.
- *Admissible classes.* By CRT, the t satisfying conditions 1 and 2 and condition 3 for p ≤ y form
  - A = φ(R) · ∏_{p | P} (p − 3) residue classes mod L = Q·R·P;
  - so their density is δ₀ = A/L > 0.
- *Removing large primes of B.*
  - Among t ≤ X in these classes, those with some p ∈ B, p > y, dividing t(Ct − 1)(Ct + 1) number at most Σ_{p∈B, y<p≤CX+1} 3·(δ₀X/p + A).
  - The first part is at most δ₀X/2. The second part is at most 3A·π(CX+1) = o(X).
- *Conclusion.* At least δ₀X/2 − o(X) values t ≤ X satisfy conditions 1 to 3. The corresponding n = Ct − 1 ≤ CX give a set of runs with lower density at least δ₀/(2C) > 0. ∎

**Remark.** Combining this with the Frantzikinakis–Lemańczyk–de la Rue strong-stationarity argument (README §5), the open case of Erdős #436 is the non-pretentious, rational-spectrum ("hidden rotation") one.
