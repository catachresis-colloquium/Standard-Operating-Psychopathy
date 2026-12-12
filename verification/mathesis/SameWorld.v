(* SPDX-License-Identifier: MPL-2.0 *)
(* Standalone Rocq candidate. SameWorld.agda (ordinary profile) and
   Umwelt.agda. sigT retains the starting state; observations use eq.
   Only the prelude. No functional extensionality or classical choice. *)

Section Machine.
  Context {I W : Type} (step : W -> I -> W).

  Fixpoint run (w : W) (xs : list I) : W :=
    match xs with
    | nil => w
    | cons i tail => run (step w i) tail
    end.

  Section View.
    Context {P : Type} (see : W -> P).
    Definition beh w xs := see (run w xs).
    Definition same w v := forall xs, beh w xs = beh v xs.
    Definition same_refl w : same w w := fun _ => eq_refl.
    Definition same_sym w v (r : same w v) : same v w := fun xs => eq_sym (r xs).
    Definition same_trans w v u (r : same w v) (s : same v u) : same w u :=
      fun xs => eq_trans (r xs) (s xs).

    Record Bisimulation (R : W -> W -> Type) : Type := {
      now : forall w v, R w v -> see w = see v;
      later : forall w v, R w v -> forall i, R (step w i) (step v i)
    }.
    Definition same_bisim : Bisimulation same :=
      Build_Bisimulation same (fun w v h => h nil) (fun w v h i xs => h (cons i xs)).

    Fixpoint greatest R (b : Bisimulation R) w v (r : R w v) (xs : list I)
      {struct xs} : beh w xs = beh v xs :=
      match xs with
      | nil => now R b w v r
      | cons i tail => greatest R b (step w i) (step v i) (later R b w v r i) tail
      end.
  End View.

  Section Two.
    Context {P Q : Type} (p : W -> P) (q : W -> Q).
    Definition Coherent x y := { w : W & ((p w = x) * (q w = y))%type }.
    Definition SameWorld (l : list I -> P) (r : list I -> Q) :=
      { w : W & ((forall xs, beh p w xs = l xs) * (forall xs, beh q w xs = r xs))%type }.
    Definition sound w : SameWorld (beh p w) (beh q w) :=
      existT _ w (pair (fun _ => eq_refl) (fun _ => eq_refl)).
    Definition after {A : Type} (l : list I -> A) (i : I) xs := l (cons i xs).
    Definition stable l r (h : SameWorld l r) i : SameWorld (after l i) (after r i) :=
      match h with
      | existT _ w (a,b) => existT _ (step w i)
          (pair (fun xs => a (cons i xs)) (fun xs => b (cons i xs)))
      end.
    Definition Moments (l : list I -> P) (r : list I -> Q) := forall xs, Coherent (l xs) (r xs).
    Definition weaker l r (h : SameWorld l r) : Moments l r :=
      match h with
      | existT _ w (a,b) => fun xs => existT _ (run w xs) (a xs, b xs)
      end.
  End Two.

  Section Secret.
    Context {P : Type} (see : W -> P) (hidden : I -> bool) (R : W -> W -> Type)
      (chain : forall w v u, R w v -> R v u -> R w u)
      (out : forall w v, R w v -> see w = see v)
      (advance : forall w v, R w v -> forall i, R (step w i) (step v i))
      (silent : forall w i, hidden i = true -> R (step w i) w).

    Fixpoint purge (xs : list I) :=
      match xs with
      | nil => nil
      | cons i tail => if hidden i then purge tail else cons i (purge tail)
      end.

    Fixpoint unwind w v (r : R w v) (xs : list I) {struct xs} :
      R (run w xs) (run v (purge xs)) :=
      match xs with
      | nil => r
      | cons i tail =>
        (match hidden i as h return hidden i = h ->
          R (run (step w i) tail) (run v (if h then purge tail else cons i (purge tail))) with
         | true => fun eqn => unwind (step w i) v (chain _ _ _ (silent w i eqn) r) tail
         | false => fun _ => unwind (step w i) (step v i) (advance w v r i) tail
         end) eq_refl
      end.

    Theorem no_leak w (r : R w w) xs : beh see w xs = beh see w (purge xs).
    Proof. exact (out _ _ (unwind w w r xs)). Qed.

    Theorem indistinguishable w v (r : R w v) (loop : R v v) xs ys
      (e : purge xs = purge ys) : beh see w xs = beh see v ys.
    Proof.
      exact (eq_trans (out _ _ (unwind w v r xs))
             (eq_trans (f_equal (beh see v) e) (eq_sym (no_leak v loop ys)))).
    Qed.
  End Secret.
End Machine.

Module Gaslight.
  Definition still (w : bool) (_ : unit) := w.
  Definition bit (w : bool) := w.
  Definition blank (_ : bool) := tt.
  Definition turn (xs : list unit) := match xs with nil => true | cons _ _ => false end.
  Definition mute (_ : list unit) := tt.
  Definition moments : @Moments unit bool bool unit bit blank turn mute :=
    fun xs => existT _ (turn xs) (eq_refl, eq_refl).
  Theorem not_same : SameWorld still bit blank turn mute -> False.
  Proof.
    intros [w [a b]].
    pose proof (eq_trans (eq_sym (a nil)) (a (cons tt nil))) as impossible.
    discriminate impossible.
  Qed.
End Gaslight.

Section Shared.
  Context {I W F C K A C' K' A' : Type} (step : W -> I -> W)
    (f : W -> F) (c : W -> C) (k : W -> K) (a : W -> A)
    (c' : W -> C') (k' : W -> K') (a' : W -> A').
  Let p := fun w => (f w, (c w, k w, a w)).
  Let q := fun w => (f w, (c' w, k' w, a' w)).
  Theorem agreement l r (h : SameWorld step p q l r) xs : fst (l xs) = fst (r xs).
  Proof.
    destruct h as [w [x y]].
    exact (eq_trans (eq_sym (f_equal fst (x xs))) (f_equal fst (y xs))).
  Qed.
End Shared.

Section Host.
  Context {I W H : Type} (step : W -> I -> W) (tick : H -> I -> H)
    (decode : H -> W) (commute : forall h i, decode (tick h i) = step (decode h) i).
  Theorem replay h xs : decode (run tick h xs) = run step (decode h) xs.
  Proof.
    revert h. induction xs as [|i rest ih]; intro h.
    - reflexivity.
    - exact (eq_trans (ih (tick h i)) (f_equal (fun w => run step w rest) (commute h i))).
  Qed.

  Context {P Q : Type} (p : W -> P) (q : W -> Q) (send : H -> P) (send' : H -> Q)
    (l : forall h, p (decode h) = send h) (r : forall h, q (decode h) = send' h).
  Definition implements h : SameWorld step p q (beh tick send h) (beh tick send' h) :=
    existT _ (decode h)
      (pair (fun xs => eq_trans (eq_sym (f_equal p (replay h xs))) (l (run tick h xs)))
            (fun xs => eq_trans (eq_sym (f_equal q (replay h xs))) (r (run tick h xs)))).
End Host.

Section Release.
  Context {I W R E : Type} (step : W -> I -> W) (read : W -> R)
    (emit : W -> I -> option E) (update : R -> E -> R).
  Definition next (r : R) (e : option E) :=
    match e with None => r | Some x => update r x end.
  Definition prepend (e : option E) (es : list E) :=
    match e with None => es | Some x => cons x es end.
  Fixpoint releases w (xs : list I) : list E :=
    match xs with
    | nil => nil
    | cons i rest => prepend (emit w i) (releases (step w i) rest)
    end.
  Theorem consume r e es : run update (next r e) es = run update r (prepend e es).
  Proof. destruct e; reflexivity. Qed.

  Context (law : forall w i, read (step w i) = next (read w) (emit w i)).
  Theorem factor w xs : read (run step w xs) = run update (read w) (releases w xs).
  Proof.
    revert w. induction xs as [|i rest ih]; intro w.
    - reflexivity.
    - exact (eq_trans (ih (step w i))
        (eq_trans (f_equal (fun r => run update r (releases (step w i) rest)) (law w i))
                  (consume (read w) (emit w i) (releases (step w i) rest)))).
  Qed.
  Theorem delimited w v xs ys (start : read w = read v)
    (events : releases w xs = releases v ys) : read (run step w xs) = read (run step v ys).
  Proof.
    rewrite (factor w xs), (factor v ys), start, events. reflexivity.
  Qed.
End Release.
