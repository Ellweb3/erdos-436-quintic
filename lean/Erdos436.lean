import Mathlib

/-!
# Erdős problem 436: character-type labelings have runs of three

Let `k` be odd. We consider a "labeling" `f : ℕ → ZMod k` that is completely additive on
positive integers (think: `f n` is the class of `n` in `ℚ^× / (ℚ^×)^k`-type labels, so that
`n` is a `k`-th power residue iff `f n = 0`). We show that if `f` agrees with an odd-order
character `ψ` modulo `Q` at every prime not dividing `Q`, then `f` vanishes at three consecutive
integers, namely `Q^k - 1, Q^k, Q^k + 1`.
-/

open Multiplicative

namespace Erdos436

/-- A completely additive function agrees with the character on all positive integers
coprime to `Q`. -/
lemma eq_char_of_coprime {k Q : ℕ} (f : ℕ → ZMod k)
    (hf : ∀ a b : ℕ, 1 ≤ a → 1 ≤ b → f (a * b) = f a + f b)
    (ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k))
    (hψ : ∀ (p : ℕ) (hp : p.Prime) (hpQ : ¬ p ∣ Q),
      f p = toAdd (ψ (ZMod.unitOfCoprime p ((Nat.Prime.coprime_iff_not_dvd hp).2 hpQ)))) :
    ∀ n : ℕ, 1 ≤ n → ∀ h : n.Coprime Q, f n = toAdd (ψ (ZMod.unitOfCoprime n h)) := by
  intro n
  induction n using Nat.recOnMul with
  | zero => intro h; omega
  | one =>
    intro _ h
    have h1 : f 1 = 0 := by
      have := hf 1 1 le_rfl le_rfl
      simp only [mul_one] at this
      exact left_eq_add.mp this
    have hu : ZMod.unitOfCoprime 1 h = 1 := by ext; simp
    rw [h1, hu, map_one, toAdd_one]
  | prime p hp =>
    intro _ h
    exact hψ p hp ((Nat.Prime.coprime_iff_not_dvd hp).1 h)
  | mul a b iha ihb =>
    intro hab h
    have ha : 1 ≤ a := Nat.pos_of_ne_zero (fun h0 => by simp [h0] at hab)
    have hb : 1 ≤ b := Nat.pos_of_ne_zero (fun h0 => by simp [h0] at hab)
    have hcop := Nat.coprime_mul_iff_left.1 h
    have hu : ZMod.unitOfCoprime (a * b) h =
        ZMod.unitOfCoprime a hcop.1 * ZMod.unitOfCoprime b hcop.2 := by
      ext; simp
    rw [hf a b ha hb, iha ha hcop.1, ihb hb hcop.2, hu, map_mul, toAdd_mul]

/-- **Three consecutive `k`-th power residues for character-type labelings.**

Let `k` be odd and let `f : ℕ → ZMod k` be completely additive on the positive integers.
Suppose that for every prime `p ∤ Q` the label `f p` equals `ψ(p mod Q)`, where
`ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k)` is a Dirichlet character modulo `Q` of order dividing
`k` (written additively). Then, with `n = Q^k - 1`, we have `n ≥ 1` and
`f n = f (n+1) = f (n+2) = 0`, i.e. `n, n+1, n+2` all have label `0` ("are `k`-th power
residues").

Proof idea: on integers coprime to `Q`, `f` coincides with `ψ`; since `k` is odd and
`2 • ψ(-1) = ψ(1) = 0`, we get `ψ(-1) = 0`, so `f (Q^k ∓ 1) = ψ(∓1) = 0`; and
`f (Q^k) = k • f Q = 0` in `ZMod k`.

Meaning for Erdős problem 436: any labeling that agrees with an odd-order character outside the
primes dividing `Q` has three consecutive `k`-th power residues (located at `Q^k - 1`). This is
why character-type constructions, which give `Λ(k,4) = ∞` (Graham) and `Λ(k,3) = ∞` for even `k`,
cannot give `Λ(k,3) = ∞` for odd `k`. -/
theorem run_of_character_labeling {k Q : ℕ} (hk : Odd k) (hQ : 2 ≤ Q) (f : ℕ → ZMod k)
    (hf : ∀ a b : ℕ, 1 ≤ a → 1 ≤ b → f (a * b) = f a + f b)
    (ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k))
    (hψ : ∀ (p : ℕ) (hp : p.Prime) (hpQ : ¬ p ∣ Q),
      f p = toAdd (ψ (ZMod.unitOfCoprime p ((Nat.Prime.coprime_iff_not_dvd hp).2 hpQ)))) :
    1 ≤ Q ^ k - 1 ∧ f (Q ^ k - 1) = 0 ∧ f (Q ^ k - 1 + 1) = 0 ∧ f (Q ^ k - 1 + 2) = 0 := by
  have hk0 : k ≠ 0 := by rintro rfl; exact absurd hk (by decide)
  have hQk : Q ≤ Q ^ k := Nat.le_self_pow hk0 Q
  have hchar := eq_char_of_coprime f hf ψ hψ
  -- Step 2: ψ(-1) = 0.
  have hneg : toAdd (ψ (-1)) = 0 := by
    have h2 : toAdd (ψ (-1)) + toAdd (ψ (-1)) = 0 := by
      rw [← toAdd_mul, ← map_mul, neg_one_mul, neg_neg, map_one, toAdd_one]
    obtain ⟨m, rfl⟩ := hk
    have hcast : ((2 * m + 1 : ℕ) : ZMod (2 * m + 1)) = 0 := ZMod.natCast_self _
    push_cast at hcast
    linear_combination (toAdd (ψ (-1))) * hcast - (m : ZMod (2 * m + 1)) * h2
  -- Casts of `Q ^ k` into `ZMod Q` vanish.
  have hQk0 : ((Q ^ k : ℕ) : ZMod Q) = 0 := by
    rw [Nat.cast_pow, ZMod.natCast_self, zero_pow hk0]
  refine ⟨by omega, ?_, ?_, ?_⟩
  · -- Q^k - 1 ≡ -1 (mod Q)
    have hc : ((Q ^ k - 1 : ℕ) : ZMod Q) = -1 := by
      rw [Nat.cast_sub (by omega), hQk0, Nat.cast_one, zero_sub]
    have hcop : (Q ^ k - 1).Coprime Q := by
      rw [← ZMod.isUnit_iff_coprime, hc]; exact isUnit_one.neg
    have hu : ZMod.unitOfCoprime (Q ^ k - 1) hcop = -1 := by
      ext; simp [hc]
    rw [hchar _ (by omega) hcop, hu, hneg]
  · -- f (Q^k) = k • f Q = 0
    rw [Nat.sub_add_cancel (by omega)]
    have hpow : ∀ j : ℕ, f (Q ^ j) = (j : ZMod k) * f Q := by
      intro j
      induction j with
      | zero =>
        have := hf 1 1 le_rfl le_rfl
        simp only [mul_one] at this
        simpa using left_eq_add.mp this
      | succ j ih =>
        rw [pow_succ, hf _ _ (Nat.one_le_pow _ _ (by omega)) (by omega), ih]
        push_cast; ring
    rw [hpow, ZMod.natCast_self, zero_mul]
  · -- Q^k + 1 ≡ 1 (mod Q)
    have he : Q ^ k - 1 + 2 = Q ^ k + 1 := by omega
    rw [he]
    have hc : ((Q ^ k + 1 : ℕ) : ZMod Q) = 1 := by
      rw [Nat.cast_add, hQk0, Nat.cast_one, zero_add]
    have hcop : (Q ^ k + 1).Coprime Q := by
      rw [← ZMod.isUnit_iff_coprime, hc]; exact isUnit_one
    have hu : ZMod.unitOfCoprime (Q ^ k + 1) hcop = 1 := by
      ext; simp [hc]
    rw [hchar _ (by omega) hcop, hu, map_one, toAdd_one]

/-- Corollary: a character-type labeling (odd `k`) has a run of three consecutive integers with
label `0`. -/
theorem exists_run_of_character_labeling {k Q : ℕ} (hk : Odd k) (hQ : 2 ≤ Q) (f : ℕ → ZMod k)
    (hf : ∀ a b : ℕ, 1 ≤ a → 1 ≤ b → f (a * b) = f a + f b)
    (ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k))
    (hψ : ∀ (p : ℕ) (hp : p.Prime) (hpQ : ¬ p ∣ Q),
      f p = toAdd (ψ (ZMod.unitOfCoprime p ((Nat.Prime.coprime_iff_not_dvd hp).2 hpQ)))) :
    ∃ n ≥ 1, f n = 0 ∧ f (n + 1) = 0 ∧ f (n + 2) = 0 := by
  obtain ⟨h1, h2, h3, h4⟩ := run_of_character_labeling hk hQ f hf ψ hψ
  exact ⟨Q ^ k - 1, h1, h2, h3, h4⟩

end Erdos436

#print axioms Erdos436.run_of_character_labeling
#print axioms Erdos436.exists_run_of_character_labeling
