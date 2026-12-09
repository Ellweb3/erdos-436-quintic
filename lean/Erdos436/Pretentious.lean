import Erdos436

/-!
# Erdős problem 436: character-type labelings with finitely many exceptional primes

We strengthen `Erdos436.run_of_character_labeling`: it suffices that the completely additive
labeling `f : ℕ → ZMod k` (with `k` odd) agrees with a character `ψ` modulo `Q` at all primes
`p ∤ Q` outside a finite exceptional set `B`. The labels of primes in `B` and of primes dividing
`Q` are arbitrary.

Proof: put `N = 2 * Q * ∏_{p ∈ B prime} p` and `n = N^k - 1`. Then `f (N^k) = k • f N = 0`, while
`N^k ∓ 1` are coprime to `N`, so all their prime factors are "good" (do not divide `Q`, not in
`B`); there `f` agrees with `ψ`, and `N^k ∓ 1 ≡ ∓1 (mod Q)` with `ψ(∓1) = 0` for odd `k`.

Remark (stated, not formalized here): the infinite version, where `B` is any set of primes with
`∑_{p ∈ B} 1/p < ∞` (i.e. `f` "pretends" to be `ψ`), is proved on paper in `docs/pretentious.md`
by a sieve/counting argument over `n = C t - 1` with `C` a suitable `k`-th power.
-/

open Multiplicative

namespace Erdos436

/-- A completely additive function agrees with the character on all positive integers coprime to
`Q` whose prime factors avoid the exceptional set `B`. -/
lemma eq_char_of_good {k Q : ℕ} (f : ℕ → ZMod k)
    (hf : ∀ a b : ℕ, 1 ≤ a → 1 ≤ b → f (a * b) = f a + f b)
    (ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k)) (B : Finset ℕ)
    (hψ : ∀ (p : ℕ) (hp : p.Prime) (hpQ : ¬ p ∣ Q), p ∉ B →
      f p = toAdd (ψ (ZMod.unitOfCoprime p ((Nat.Prime.coprime_iff_not_dvd hp).2 hpQ)))) :
    ∀ n : ℕ, 1 ≤ n → (∀ p : ℕ, p.Prime → p ∣ n → p ∉ B) →
      ∀ h : n.Coprime Q, f n = toAdd (ψ (ZMod.unitOfCoprime n h)) := by
  intro n
  induction n using Nat.recOnMul with
  | zero => intro h; omega
  | one =>
    intro _ _ h
    have h1 : f 1 = 0 := by
      have := hf 1 1 le_rfl le_rfl
      simp only [mul_one] at this
      exact left_eq_add.mp this
    have hu : ZMod.unitOfCoprime 1 h = 1 := by ext; simp
    rw [h1, hu, map_one, toAdd_one]
  | prime p hp =>
    intro _ hB h
    exact hψ p hp ((Nat.Prime.coprime_iff_not_dvd hp).1 h) (hB p hp dvd_rfl)
  | mul a b iha ihb =>
    intro hab hB h
    have ha : 1 ≤ a := Nat.pos_of_ne_zero (fun h0 => by simp [h0] at hab)
    have hb : 1 ≤ b := Nat.pos_of_ne_zero (fun h0 => by simp [h0] at hab)
    have hcop := Nat.coprime_mul_iff_left.1 h
    have hu : ZMod.unitOfCoprime (a * b) h =
        ZMod.unitOfCoprime a hcop.1 * ZMod.unitOfCoprime b hcop.2 := by
      ext; simp
    rw [hf a b ha hb, iha ha (fun p hp hpa => hB p hp (dvd_mul_of_dvd_left hpa b)) hcop.1,
      ihb hb (fun p hp hpb => hB p hp (dvd_mul_of_dvd_right hpb a)) hcop.2, hu, map_mul,
      toAdd_mul]

/-- **Three consecutive `k`-th power residues for labelings that agree with an odd-order
character outside finitely many primes.**

Let `k` be odd, `Q ≥ 1`, `f : ℕ → ZMod k` completely additive on positive integers, and
`ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k)`. If `f p = ψ(p mod Q)` for every prime `p ∤ Q` with
`p ∉ B` (`B` finite; labels at primes in `B` or dividing `Q` are arbitrary), then `f` vanishes at
three consecutive positive integers. (`Q = 1` is allowed: then `ψ` is trivial.) -/
theorem run_of_character_labeling_off_finite {k Q : ℕ} (hk : Odd k) (hQ : 1 ≤ Q)
    (f : ℕ → ZMod k) (hf : ∀ a b : ℕ, 1 ≤ a → 1 ≤ b → f (a * b) = f a + f b)
    (ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k)) (B : Finset ℕ)
    (hψ : ∀ (p : ℕ) (hp : p.Prime) (hpQ : ¬ p ∣ Q), p ∉ B →
      f p = toAdd (ψ (ZMod.unitOfCoprime p ((Nat.Prime.coprime_iff_not_dvd hp).2 hpQ)))) :
    ∃ n ≥ 1, f n = 0 ∧ f (n + 1) = 0 ∧ f (n + 2) = 0 := by
  have hk0 : k ≠ 0 := by rintro rfl; exact absurd hk (by decide)
  set P : ℕ := ∏ p ∈ B.filter Nat.Prime, p with hPdef
  have hP : 1 ≤ P := Nat.one_le_iff_ne_zero.2 <| Finset.prod_ne_zero_iff.2 fun p hp =>
    (Finset.mem_filter.1 hp).2.ne_zero
  set N : ℕ := 2 * Q * P with hNdef
  have hN : 2 ≤ N := by
    have : 1 ≤ Q * P := Nat.one_le_iff_ne_zero.2 (by positivity)
    rw [hNdef, mul_assoc]; omega
  have hNk : N ≤ N ^ k := Nat.le_self_pow hk0 N
  have hQN : Q ∣ N := ⟨2 * P, by rw [hNdef]; ring⟩
  have hchar := eq_char_of_good f hf ψ B hψ
  -- ψ(-1) = 0 since `k` is odd.
  have hneg : toAdd (ψ (-1)) = 0 := by
    have h2 : toAdd (ψ (-1)) + toAdd (ψ (-1)) = 0 := by
      rw [← toAdd_mul, ← map_mul, neg_one_mul, neg_neg, map_one, toAdd_one]
    obtain ⟨m, rfl⟩ := hk
    have hcast : ((2 * m + 1 : ℕ) : ZMod (2 * m + 1)) = 0 := ZMod.natCast_self _
    push_cast at hcast
    linear_combination (toAdd (ψ (-1))) * hcast - (m : ZMod (2 * m + 1)) * h2
  have hNk0 : ((N ^ k : ℕ) : ZMod Q) = 0 := by
    rw [ZMod.natCast_eq_zero_iff]; exact dvd_pow hQN hk0
  -- Prime factors of `N^k - 1` and `N^k + 1` do not divide `N`, hence are not in `B`.
  have hgood : ∀ m : ℕ, (N ^ k = m + 1 ∨ m = N ^ k + 1) →
      ∀ p : ℕ, p.Prime → p ∣ m → p ∉ B := by
    intro m hm p hp hpm hpB
    have hpN : p ∣ N := by
      have : p ∣ P := Finset.dvd_prod_of_mem _ (Finset.mem_filter.2 ⟨hpB, hp⟩)
      exact dvd_mul_of_dvd_right this _
    have hpNk : p ∣ N ^ k := dvd_pow hpN hk0
    rcases hm with hm | hm
    · have : p ∣ 1 := (Nat.dvd_add_right hpm).1 (hm ▸ hpNk)
      exact hp.one_lt.ne' (Nat.dvd_one.1 this)
    · have : p ∣ 1 := (Nat.dvd_add_right hpNk).1 (hm ▸ hpm)
      exact hp.one_lt.ne' (Nat.dvd_one.1 this)
  refine ⟨N ^ k - 1, by omega, ?_, ?_, ?_⟩
  · -- N^k - 1 ≡ -1 (mod Q)
    have hc : ((N ^ k - 1 : ℕ) : ZMod Q) = -1 := by
      rw [Nat.cast_sub (by omega), hNk0, Nat.cast_one, zero_sub]
    have hcop : (N ^ k - 1).Coprime Q := by
      rw [← ZMod.isUnit_iff_coprime, hc]; exact isUnit_one.neg
    have hu : ZMod.unitOfCoprime (N ^ k - 1) hcop = -1 := by
      ext; simp [hc]
    rw [hchar _ (by omega) (hgood _ (Or.inl (by omega))) hcop, hu, hneg]
  · -- f (N^k) = k • f N = 0
    rw [Nat.sub_add_cancel (by omega)]
    have hpow : ∀ j : ℕ, f (N ^ j) = (j : ZMod k) * f N := by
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
  · -- N^k + 1 ≡ 1 (mod Q)
    have he : N ^ k - 1 + 2 = N ^ k + 1 := by omega
    rw [he]
    have hc : ((N ^ k + 1 : ℕ) : ZMod Q) = 1 := by
      rw [Nat.cast_add, hNk0, Nat.cast_one, zero_add]
    have hcop : (N ^ k + 1).Coprime Q := by
      rw [← ZMod.isUnit_iff_coprime, hc]; exact isUnit_one
    have hu : ZMod.unitOfCoprime (N ^ k + 1) hcop = 1 := by
      ext; simp [hc]
    rw [hchar _ (by omega) (hgood _ (Or.inr rfl)) hcop, hu, map_one, toAdd_one]

end Erdos436

#print axioms Erdos436.run_of_character_labeling_off_finite
