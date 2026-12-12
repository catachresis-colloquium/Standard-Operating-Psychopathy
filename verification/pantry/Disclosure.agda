{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- A small protocol, not a model of the whole Rust machine. The listener
-- remembers a check and an answer about the second voice. Changing that
-- voice retires the old answer. Neither memory follows the hidden world.
module Disclosure where

open import Agda.Builtin.Bool using (Bool)
open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.List using (List; []; _∷_)
open import Agda.Builtin.Maybe using (Maybe; nothing; just)
open import Agda.Builtin.Sigma using (_,_)
open import SameWorld using (_×_; ⊥)
open import Umwelt using (module Release)
open import Pantry

Memory = Maybe Bool × Maybe Bool
Scene = Ward × Memory
Page = View × Memory
page : Scene → Page
page (w , m) = see w , m

data Action : Set where
  act : Input → Action
  check ask : Action

move : Scene → Action → Scene
move (w , a , b) (act (right p)) = step w (right p) , a , nothing
move (w , m) (act i) = step w i , m
move (w , a , b) check = w , just (look w) , b
move (w , a , b) ask = w , a , just (ask-second w)

-- Independent allow-list: who repeated which line, observed presence, or
-- whether the second speaker looked. No witness, ticket, or borrow event.
data Event : Set where
  first-voice second-voice : Person → Event
  present first-hand : Bool → Event

permit : Scene → Action → Maybe Event
permit _ (act (left p))  = just (first-voice p)
permit _ (act (right p)) = just (second-voice p)
permit _ (act borrow)    = nothing
permit (w , _) check = just (present (look w))
permit (w , _) ask   = just (first-hand (ask-second w))

update : Page → Event → Page
update (v , m) (first-voice p) = revoice (left p) v , m
update (v , a , b) (second-voice p) = revoice (right p) v , a , nothing
update (v , a , b) (present x) = v , just x , b
update (v , a , b) (first-hand x) = v , a , just x

module R = Release move page permit update
law : R.Law
law s (act (left _)) = refl
law s (act (right _)) = refl
law s (act borrow) = refl
law s check = refl
law s ask = refl

-- The whole page, after arbitrary interleavings of secret borrows,
-- retellings, questions and inspections. Not the stronger (false) A6
-- assertion that a borrow stays invisible through a later inspection.
limited : ∀ s t xs ys → page s ≡ page t → R.releases s xs ≡ R.releases t ys →
          page (R.Source.run s xs) ≡ page (R.Source.run t ys)
limited = R.delimited law

initial : Ward → Scene
initial w = w , nothing , nothing

-- Inspecting before the borrow leaves the same personal record. Reversing
-- that order gives an actual, authorised difference.
stale : page (R.Source.run (initial copied) (check ∷ act borrow ∷ [])) ≡
        page (move (initial checked) check)
stale = limited (initial copied) (initial checked) (check ∷ act borrow ∷ []) (check ∷ []) refl refl

fresh : page (R.Source.run (initial copied) (act borrow ∷ check ∷ [])) ≡
        page (move (initial checked) check) → ⊥
fresh ()

question : R.releases (initial copied) (ask ∷ []) ≡ R.releases (initial checked) (ask ∷ []) → ⊥
question ()
