/- SPDX-License-Identifier: MPL-2.0
   Lean core re-proof candidate for SameWorld.agda (ordinary profile) and
   Umwelt.agda. Subtype keeps the witness; Eq is propositional. Bisimulation
   and unwinding allow proof-relevant relations. No extensionality principle.
-/
namespace SameWorld
noncomputable section

variable {I W P Q : Type}

def run (step : W → I → W) (w : W) (xs : List I) : W :=
  List.rec (motive := fun _ => W → W) (fun v => v)
    (fun i _ tail v => tail (step v i)) xs w

def beh (step : W → I → W) (p : W → P) (w : W) (xs : List I) := p (run step w xs)

def Same (step : W → I → W) (p : W → P) (w v : W) :=
  ∀ xs, Eq (beh step p w xs) (beh step p v xs)

section View
variable {step : W → I → W} {p : W → P} {w v u : W}

theorem sameRefl (step : W → I → W) (p : W → P) (w : W) : Same step p w w :=
  fun _ => rfl

theorem sameSym (a : Same step p w v) : Same step p v w := fun xs => Eq.symm (a xs)

theorem sameTrans (a : Same step p w v) (b : Same step p v u) : Same step p w u :=
  fun xs => Eq.trans (a xs) (b xs)

structure Bisimulation (step : W → I → W) (p : W → P) (R : W → W → Sort z) where
  now : ∀ x y, R x y → Eq (p x) (p y)
  later : ∀ x y, R x y → ∀ i, R (step x i) (step y i)

def sameBisim (step : W → I → W) (p : W → P) : Bisimulation step p (Same step p) :=
  Bisimulation.mk (fun _ _ h => h List.nil)
    (fun _ _ h i xs => h (List.cons i xs))

theorem greatest {R : W → W → Sort z} (b : Bisimulation step p R) (r : R w v) :
    Same step p w v := fun xs =>
  List.rec (motive := fun ys => ∀ x y, R x y → Eq (beh step p x ys) (beh step p y ys))
    b.now (fun i _ ih x y h => ih _ _ (b.later x y h i)) xs w v r
end View

def Coherent (p : W → P) (q : W → Q) (x : P) (y : Q) :=
  Subtype (fun w => And (Eq (p w) x) (Eq (q w) y))

def Joint (step : W → I → W) (p : W → P) (q : W → Q) (l : List I → P) (r : List I → Q) :=
  Subtype (fun w => And (∀ xs, Eq (beh step p w xs) (l xs))
                         (∀ xs, Eq (beh step q w xs) (r xs)))

def sound (step : W → I → W) (p : W → P) (q : W → Q) (w : W) :
    Joint step p q (beh step p w) (beh step q w) :=
  Subtype.mk w (And.intro (fun _ => rfl) (fun _ => rfl))

def after (l : List I → P) (i : I) (xs : List I) := l (List.cons i xs)

def stable {step : W → I → W} {p : W → P} {q : W → Q} {l : List I → P} {r : List I → Q}
    (h : Joint step p q l r) (i : I) : Joint step p q (after l i) (after r i) :=
  Subtype.mk (step h.val i) (And.intro (fun xs => h.property.left (List.cons i xs))
                                      (fun xs => h.property.right (List.cons i xs)))

def Moments (p : W → P) (q : W → Q) (l : List I → P) (r : List I → Q) :=
  ∀ xs, Coherent p q (l xs) (r xs)

def weaker {step : W → I → W} {p : W → P} {q : W → Q} {l : List I → P} {r : List I → Q}
    (h : Joint step p q l r) : Moments p q l r := fun xs =>
  Subtype.mk (run step h.val xs) (And.intro (h.property.left xs) (h.property.right xs))

namespace Gaslight
def still (w : Bool) (_ : Unit) := w
def bit (w : Bool) := w
def blank (_ : Bool) := Unit.unit
def turn (xs : List Unit) := List.rec (motive := fun _ => Bool) true (fun _ _ _ => false) xs
def mute (_ : List Unit) := Unit.unit

def moments : Moments bit blank turn mute :=
  fun xs => Subtype.mk (turn xs) (And.intro rfl rfl)

theorem notSame (h : Joint still bit blank turn mute) : False :=
  Eq.subst (motive := fun b => Bool.rec (motive := fun _ => Prop) False True b)
    (Eq.trans (Eq.symm (h.property.left List.nil))
      (h.property.left (List.cons Unit.unit List.nil))) True.intro
end Gaslight

def keep (i : I) (tail : List I) (b : Bool) :=
  Bool.rec (motive := fun _ => List I) (List.cons i tail) tail b

def purge (hidden : I → Bool) (xs : List I) :=
  List.rec (motive := fun _ => List I) List.nil (fun i _ tail => keep i tail (hidden i)) xs

structure Sealed (step : W → I → W) (p : W → P) (hidden : I → Bool) (R : W → W → Sort z) where
  chain : ∀ x y t, R x y → R y t → R x t
  out : ∀ x y, R x y → Eq (p x) (p y)
  advance : ∀ x y, R x y → ∀ i, R (step x i) (step y i)
  silent : ∀ x i, Eq (hidden i) true → R (step x i) x

section Epoch
variable {step : W → I → W} {p : W → P} {hidden : I → Bool} {R : W → W → Sort z}

def unwind (s : Sealed step p hidden R) (xs : List I) :
    ∀ w v, R w v → R (run step w xs) (run step v (purge hidden xs)) :=
  List.rec (motive := fun ys => ∀ w v, R w v → R (run step w ys) (run step v (purge hidden ys)))
    (fun _ _ r => r)
    (fun i tail ih w v r =>
      Bool.rec (motive := fun b => Eq (hidden i) b →
        R (run step (step w i) tail) (run step v (keep i (purge hidden tail) b)))
        (fun _ => ih _ _ (s.advance w v r i))
        (fun e => ih _ _ (s.chain _ _ _ (s.silent w i e) r)) (hidden i) rfl) xs

theorem noLeak (s : Sealed step p hidden R) {w : W} (loop : R w w) (xs : List I) :
    Eq (beh step p w xs) (beh step p w (purge hidden xs)) :=
  s.out _ _ (unwind s xs w w loop)

theorem indistinguishable (s : Sealed step p hidden R) {w v : W} (r : R w v) (loop : R v v)
    (xs ys : List I) (e : Eq (purge hidden xs) (purge hidden ys)) :
    Eq (beh step p w xs) (beh step p v ys) :=
  Eq.trans (s.out _ _ (unwind s xs w v r))
    (Eq.trans (congrArg (beh step p v) e) (Eq.symm (noLeak s loop ys)))
end Epoch

def render {F C K A : Type} (f : W → F) (c : W → C) (k : W → K) (a : W → A) (w : W) :=
  Prod.mk (f w) (Prod.mk (c w) (Prod.mk (k w) (a w)))

theorem agreement {F C K A D J B : Type} {step : W → I → W} {f : W → F}
    {c : W → C} {k : W → K} {a : W → A} {d : W → D} {j : W → J} {b : W → B}
    {l r} (h : Joint step (render f c k a) (render f d j b) l r) (xs : List I) :
    Eq (Prod.fst (l xs)) (Prod.fst (r xs)) :=
  Eq.trans (Eq.symm (congrArg Prod.fst (h.property.left xs)))
    (congrArg Prod.fst (h.property.right xs))

section Host
variable {H : Type} {step : W → I → W} {tick : H → I → H} {decode : H → W}

theorem replay (commute : ∀ h i, Eq (decode (tick h i)) (step (decode h) i))
    (xs : List I) : ∀ h, Eq (decode (run tick h xs)) (run step (decode h) xs) :=
  List.rec (motive := fun ys => ∀ h, Eq (decode (run tick h ys)) (run step (decode h) ys))
    (fun _ => rfl) (fun i tail ih h => Eq.trans (ih (tick h i))
      (congrArg (fun w => run step w tail) (commute h i))) xs

def implements (commute : ∀ h i, Eq (decode (tick h i)) (step (decode h) i))
    (p : W → P) (q : W → Q) (send : H → P) (send' : H → Q)
    (l : ∀ h, Eq (p (decode h)) (send h)) (r : ∀ h, Eq (q (decode h)) (send' h))
    (h : H) : Joint step p q (beh tick send h) (beh tick send' h) :=
  Subtype.mk (decode h) (And.intro
    (fun xs => Eq.trans (Eq.symm (congrArg p (replay commute xs h))) (l (run tick h xs)))
    (fun xs => Eq.trans (Eq.symm (congrArg q (replay commute xs h))) (r (run tick h xs))))
end Host

section Release
variable {R E : Type} {step : W → I → W} {read : W → R}
  {emit : W → I → Option E} {update : R → E → R}

def stepRelease (f : R → E → R) (r : R) (e : Option E) :=
  Option.rec (motive := fun _ => R) r (fun x => f r x) e

def prepend (e : Option E) (es : List E) :=
  Option.rec (motive := fun _ => List E) es (fun x => List.cons x es) e

def releases (s : W → I → W) (out : W → I → Option E) (w : W) (xs : List I) :=
  List.rec (motive := fun _ => W → List E) (fun _ => List.nil)
    (fun i _ tail u => prepend (out u i) (tail (s u i))) xs w

theorem consume (r : R) (e : Option E) (es : List E) :
    Eq (run update (stepRelease update r e) es) (run update r (prepend e es)) :=
  Option.rec (motive := fun o => Eq (run update (stepRelease update r o) es) (run update r (prepend o es)))
    rfl (fun _ => rfl) e

theorem factor (law : ∀ w i, Eq (read (step w i)) (stepRelease update (read w) (emit w i)))
    (xs : List I) : ∀ w, Eq (read (run step w xs)) (run update (read w) (releases step emit w xs)) :=
  List.rec (motive := fun ys => ∀ w,
      Eq (read (run step w ys)) (run update (read w) (releases step emit w ys)))
    (fun _ => rfl) (fun i tail ih w => Eq.trans (ih (step w i))
      (Eq.trans (congrArg (fun r => run update r (releases step emit (step w i) tail)) (law w i))
                (consume (read w) (emit w i) (releases step emit (step w i) tail)))) xs

theorem delimited (law : ∀ w i, Eq (read (step w i)) (stepRelease update (read w) (emit w i)))
    (w v : W) (xs ys : List I) (start : Eq (read w) (read v))
    (events : Eq (releases step emit w xs) (releases step emit v ys)) :
    Eq (read (run step w xs)) (read (run step v ys)) :=
  Eq.trans (factor law xs w) (Eq.trans (congrArg (fun r => run update r (releases step emit w xs)) start)
    (Eq.trans (congrArg (run update (read v)) events) (Eq.symm (factor law ys v))))
end Release
end
end SameWorld
