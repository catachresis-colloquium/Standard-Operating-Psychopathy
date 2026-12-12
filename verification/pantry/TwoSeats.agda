{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- Start AFTER the pair of lines has been said aloud to both listeners.
-- Only the questioner gets the results of asking / looking. This little
-- experiment models that conversation, not the whole Rust command set.
module TwoSeats where

open import Agda.Builtin.Bool using (Bool; true; false)
open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.Maybe using (nothing; just)
open import Agda.Builtin.Sigma using (_,_; fst; snd)
open import SameWorld using (_×_; ⊥; trans; sym)
open import Umwelt using (module Host; module Shared; module Epoch; Percept; render; shared; show; cong)
open import Pantry
open import Disclosure

-- Full host H = Scene has report trees. Abstract W retains the page and
-- two bits it will NEED for future actions, but not the original tickets.
Compact = Page × Bool × Bool
strip : Scene → Compact
strip (w , m) = page (w , m) , look w , ask-second w

resolve : Compact → Action → Compact
resolve ((v , m) , k , l) (act (left p)) = update (v , m) (first-voice p) , k , l
resolve ((v , m) , k , l) (act (right p)) = update (v , m) (second-voice p) , k , false
resolve (r , k , l) (act borrow) = r , false , l
resolve (r , k , l) check = update r (present k) , k , l
resolve (r , k , l) ask = update r (first-hand l) , k , l

commutes : ∀ s i → strip (move s i) ≡ resolve (strip s) i
commutes s (act (left p)) = refl
commutes s (act (right p)) = refl
commutes s (act borrow) = refl
commutes s check = refl
commutes s ask = refl

-- But sending the whole host, or reducing it to the current page alone,
-- would be wrong in opposite directions. No such page-only reducer exists.
not-page-only : (tick : Page → Action → Page) →
  (∀ s i → page (move s i) ≡ tick (page s) i) → ⊥
not-page-only tick ok = differ (trans (ok (initial copied) ask) (sym (ok (initial checked) ask)))
  where
  differ : page (move (initial copied) ask) ≡ page (move (initial checked) ask) → ⊥
  differ ()

data Wish : Set where try search : Wish
data Mood : Set where waiting uneasy hopeful : Mood
wish : Memory → Wish
wish (just true , _) = try
wish _ = search
mood : Memory → Mood
mood (just false , _) = uneasy
mood (just true , _) = hopeful
mood (nothing , _) = waiting

together : Compact → View
together s = fst (fst s)
remember : Compact → Memory
remember s = snd (fst s)
lead : Compact → Place
lead s = snd (snd (together s))

-- Disagreement is a reason to ask, not an oracle about which report is true.
data Plan : Set where follow : Place → Plan
                      compare : Plan
plan : View → Plan
plan ((_ , tin) , _ , tin) = follow tin
plan ((_ , drawer) , _ , drawer) = follow drawer
plan _ = compare
response : Plan → Mood
response compare = uneasy
response (follow _) = waiting

a : Compact → Percept View Memory Wish Mood
a = render together remember (λ s → wish (remember s)) (λ s → mood (remember s))
b : Compact → Percept View Place Plan Mood
b = render together lead (λ s → plan (together s)) (λ s → response (plan (together s)))

questioner : Scene → Percept View Memory Wish Mood
questioner (w , m) = show (see w) m (wish m) (mood m)
from-lines : View → Percept View Place Plan Mood
from-lines v = show v (snd (snd v)) (plan v) (response (plan v))
neighbour : Scene → Percept View Place Plan Mood
neighbour (w , m) = from-lines (see w)

module H = Host resolve move strip commutes
module Pair = H.Model.Two a b
module A = H.Impl.View questioner
module B = H.Impl.View neighbour
module Public = Shared resolve together remember (λ s → wish (remember s))
                (λ s → mood (remember s)) lead (λ s → plan (together s))
                (λ s → response (plan (together s)))

two-seats : ∀ s → Pair.SameWorld (A.beh s) (B.beh s)
two-seats = H.implements a b questioner neighbour (λ _ → refl) (λ _ → refl)

agree : ∀ s xs → shared (A.beh s xs) ≡ shared (B.beh s xs)
agree s = Public.agreement (two-seats s)

-- Non-vacuous private release, with the other seat's whole output fixed.
answers-differ : questioner (move (initial copied) ask) ≡ questioner (move (initial checked) ask) → ⊥
answers-differ ()

-- For the neighbour, even whole sequences of questions and checks are
-- silent. A new audible line is not. The two seats have different policies.
private-step : Action → Bool
private-step (act i) = hidden i
private-step check = true
private-step ask = true

_≈ₙ_ : Scene → Scene → Set
s ≈ₙ t = fst s ≈ fst t

keep : ∀ {s t} → s ≈ₙ t → ∀ i → move s i ≈ₙ move t i
keep eq (act (left p)) = cong (revoice (left p)) eq
keep eq (act (right p)) = cong (revoice (right p)) eq
keep eq (act borrow) = eq
keep eq check = eq
keep eq ask = eq

quiet : ∀ s i → private-step i ≡ true → move s i ≈ₙ s
quiet s (act borrow) yes = refl
quiet s check yes = refl
quiet s ask yes = refl

module N = Epoch move neighbour private-step _≈ₙ_ trans (cong from-lines) keep quiet

overheard-no-answer : ∀ xs ys → N.purge xs ≡ N.purge ys →
                      B.beh (initial copied) xs ≡ B.beh (initial checked) ys
overheard-no-answer = N.indistinguishable {w = initial copied} {v = initial checked} refl refl
