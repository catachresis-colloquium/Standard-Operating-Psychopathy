{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- Candidate extension of SameWorld, not a Mathesis admission or a receipt.
module Umwelt where

open import Agda.Builtin.Bool using (Bool; true)
open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.List using (List; []; _∷_)
open import Agda.Builtin.Maybe using (Maybe; nothing; just)
open import Agda.Builtin.Sigma using (_,_)
open import SameWorld using (module World; sym; trans)

cong : {A B : Set} (f : A → B) {x y : A} → x ≡ y → f x ≡ f y
cong f refl = refl

-- F is a deliberately shared readout, NOT a copy of the physical world.
-- C, K and A can differ even in type between the two observers.
record Percept (F C K A : Set) : Set where
  constructor show
  field
    shared : F
    cognition : C
    conation : K
    affect : A
open Percept public

render : {W F C K A : Set} → (W → F) → (W → C) → (W → K) → (W → A) → W → Percept F C K A
render f c k a w = show (f w) (c w) (k w) (a w)

module Shared {In W F C K A C′ K′ A′ : Set} (step : W → In → W)
              (f : W → F) (c : W → C) (k : W → K) (a : W → A)
              (c′ : W → C′) (k′ : W → K′) (a′ : W → A′) where
  open World In W step
  open Two (render f c k a) (render f c′ k′ a′)

  -- Any *witnessed* pair of behaviours agrees on every public readout,
  -- not just the initial frame. No equality on the private axes is needed.
  agreement : ∀ {l r} → SameWorld l r → ∀ xs → shared (l xs) ≡ shared (r xs)
  agreement (w , left , right) xs =
    trans (sym (cong shared (left xs))) (cong shared (right xs))

-- This is the extra obligation a host has beyond A2.sound. Its state H can
-- include caches, session machinery, etc. Refinement is a premise, not a
-- consequence of deterministic playback.
module Host {In W H : Set} (step : W → In → W) (tick : H → In → H)
            (decode : H → W)
            (commute : ∀ h i → decode (tick h i) ≡ step (decode h) i) where
  module Model = World In W step
  module Impl = World In H tick

  replay : ∀ h xs → decode (Impl.run h xs) ≡ Model.run (decode h) xs
  replay h [] = refl
  replay h (i ∷ xs) = trans (replay (tick h i) xs)
                           (cong (λ w → Model.run w xs) (commute h i))

  module _ {P Q : Set} (p : W → P) (q : W → Q) (send : H → P) (send′ : H → Q)
           (left : ∀ h → p (decode h) ≡ send h)
           (right : ∀ h → q (decode h) ≡ send′ h) where
    open Model.Two p q
    module L = Impl.View send
    module R = Impl.View send′

    implements : ∀ h → SameWorld (L.beh h) (R.beh h)
    implements h = decode h ,
      (λ xs → trans (sym (cong p (replay h xs))) (left (Impl.run h xs))) ,
      (λ xs → trans (sym (cong q (replay h xs))) (right (Impl.run h xs)))

-- A sealed epoch: no step in this alphabet declassifies a hidden cause.
-- Apply the result to each pair of corresponding prefixes. Public disclosure
-- changes the premises and starts another epoch; it is not a hidden step.
module Epoch {In W P : Set} (step : W → In → W) (see : W → P)
             (hidden : In → Bool) (_≈_ : W → W → Set)
             (chain : ∀ {a b c} → a ≈ b → b ≈ c → a ≈ c)
             (out : ∀ {w v} → w ≈ v → see w ≡ see v)
             (advance : ∀ {w v} → w ≈ v → ∀ i → step w i ≈ step v i)
             (silent : ∀ w i → hidden i ≡ true → step w i ≈ w) where
  open World In W step
  open Secret see hidden _≈_ chain out advance silent public using (purge)
  open Secret see hidden _≈_ chain out advance silent using (lemma; no-leak)

  -- Different initial states, different private inputs, same public word.
  -- The relation need not be symmetric; only the right start needs a loop.
  indistinguishable : ∀ {w v} → w ≈ v → v ≈ v → ∀ xs ys → purge xs ≡ purge ys →
                      see (run w xs) ≡ see (run v ys)
  indistinguishable {v = v} related loop xs ys eq =
    trans (out (lemma related xs))
          (trans (cong (λ zs → see (run v zs)) eq) (sym (no-leak loop ys)))

-- A disclosure is not silent. Let a policy emit zero or one event per
-- transition, computed from the *pre*-state and the input. R is the full
-- recipient state, E the independently specified vocabulary of releases.
-- The law is the one-step proof obligation, including the silent case.
module Release {In W R E : Set} (step : W → In → W) (read : W → R)
               (emit : W → In → Maybe E) (update : R → E → R) where
  module Source = World In W step
  module Sink = World E R update

  next : R → Maybe E → R
  next r nothing = r
  next r (just e) = update r e

  prepend : Maybe E → List E → List E
  prepend nothing es = es
  prepend (just e) es = e ∷ es

  releases : W → List In → List E
  releases w [] = []
  releases w (i ∷ xs) = prepend (emit w i) (releases (step w i) xs)

  consume : ∀ r e es → Sink.run (next r e) es ≡ Sink.run r (prepend e es)
  consume r nothing es = refl
  consume r (just e) es = refl

  Law = ∀ w i → read (step w i) ≡ next (read w) (emit w i)

  -- The result is a reconstruction algorithm, not just a collision test.
  factor : Law → ∀ w xs → read (Source.run w xs) ≡ Sink.run (read w) (releases w xs)
  factor law w [] = refl
  factor law w (i ∷ xs) = trans (factor law (step w i) xs)
    (trans (cong (λ r → Sink.run r suffix) (law w i)) (consume (read w) (emit w i) suffix))
    where suffix = releases (step w i) xs

  -- Works across any number of intervening intentional disclosures. Compare
  -- corresponding prefixes, not intermediate frames from different words.
  delimited : Law → ∀ w v xs ys → read w ≡ read v → releases w xs ≡ releases v ys →
              read (Source.run w xs) ≡ read (Source.run v ys)
  delimited law w v xs ys start events = trans (factor law w xs)
    (trans (cong (λ r → Sink.run r (releases w xs)) start)
      (trans (cong (Sink.run (read v)) events) (sym (factor law v ys))))
