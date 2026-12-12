{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- The sealed retelling fragment. No new inspections and no question about
-- the speaker's source in this alphabet. Those are *new observations*.
module Pantry where

open import Agda.Builtin.Bool using (Bool; true; false)
open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.List using (List; []; _∷_)
open import Agda.Builtin.Sigma using (_,_; fst; snd)
open import SameWorld using (module World; _×_; ⊥; trans)
open import Umwelt using (module Epoch; cong)

-- A sighting is distinct from the later speech acts it causes. Tickets
-- distinguish two observation events, not statistical independence.
data Person : Set where margaret jean len : Person
data Place : Set where tin drawer : Place
data Ticket : Set where first second : Ticket
record Impression : Set where
  constructor saw
  field
    place : Place
    witness : Person
    earlier : Bool
    ticket : Ticket
open Impression public

data Report : Set where
  direct : Impression → Report
  relay : Person → Report → Report

source : Report → Impression
source (direct i) = i
source (relay _ r) = source r

speaker : Report → Person
speaker (direct i) = witness i
speaker (relay p _) = p

-- Two testimony tracks and whether the key is still there.
Ward = (Report × Report) × Bool
data Input : Set where
  left right : Person → Input
  borrow : Input

step : Ward → Input → Ward
step ((a , b) , here) (left p)  = (relay p a , b) , here
step ((a , b) , here) (right p) = (a , relay p b) , here
step (claims , _) borrow = claims , false

module M = World Input Ward step

roots : Ward → Ticket × Ticket
roots ((a , b) , _) = ticket (source a) , ticket (source b)

no-new-sighting : ∀ w xs → roots (M.run w xs) ≡ roots w
no-new-sighting w [] = refl
no-new-sighting w (left p ∷ xs) = no-new-sighting (step w (left p)) xs
no-new-sighting w (right p ∷ xs) = no-new-sighting (step w (right p)) xs
no-new-sighting w (borrow ∷ xs) = no-new-sighting (step w borrow) xs

Line = Person × Place
View = Line × Line
hear : Report → Line
hear r = speaker r , place (source r)
see : Ward → View
see ((a , b) , _) = hear a , hear b

note = direct (saw tin margaret true first)
copied checked elsewhere : Ward
copied = (relay jean note , relay len note) , true
checked = (relay jean note , direct (saw tin len false second)) , true
elsewhere = (relay jean note , direct (saw drawer len false second)) , true

can-hear-place : see checked ≡ see elsewhere → ⊥
can-hear-place ()

_≈_ : Ward → Ward → Set
w ≈ v = see w ≡ see v

revoice : Input → View → View
revoice (left p) ((_ , x) , b) = (p , x) , b
revoice (right p) (a , (_ , y)) = a , (p , y)
revoice borrow pair = pair

advance : ∀ {w v} → w ≈ v → ∀ i → step w i ≈ step v i
advance eq (left p) = cong (revoice (left p)) eq
advance eq (right p) = cong (revoice (right p)) eq
advance eq borrow = eq

module Listener = M.View see
bisim : Listener.Bisimulation _≈_
Listener.Bisimulation.now bisim eq = eq
Listener.Bisimulation.later bisim eq = advance eq

-- A3: the listener cannot distinguish the origins by more retellings.
same-to-listener : Listener._~_ copied checked
same-to-listener = Listener.greatest bisim refl

hidden : Input → Bool
hidden borrow = true
hidden _ = false

silent : ∀ w i → hidden i ≡ true → step w i ≈ w
silent w borrow eq = refl

-- A6 extended to two runs. A secret move may happen in just one run.
module Closed = Epoch step see hidden _≈_ trans (λ eq → eq) advance silent
sealed : ∀ xs ys → Closed.purge xs ≡ Closed.purge ys →
          Listener.beh copied xs ≡ Listener.beh checked ys
sealed = Closed.indistinguishable {w = copied} {v = checked} refl refl

-- Both boundaries matter. A player who actually looks can tell the key
-- moved; a player who asks for the source can get a different answer.
look : Ward → Bool
look = snd
look-is-new-evidence : look (step copied borrow) ≡ look copied → ⊥
look-is-new-evidence ()

asked : Report → Bool
asked (direct _) = true
asked (relay _ _) = false
ask-second : Ward → Bool
ask-second w = asked (snd (fst w))
release : ask-second copied ≡ ask-second checked → ⊥
release ()

two? : Ticket × Ticket → Bool
two? (first , first) = false
two? (second , second) = false
two? _ = true
