= The private set — an enumeration

// SPDX-License-Identifier: CC-BY-SA-4.0

[.lead]
The release rule's R2 is quantified over *all values private to other seats*,
and until now nobody had enumerated that set. This file is the enumeration. It
is a **specification artefact**: a table of beliefs about the implementation,
with the expression that decides each one, and a list of the channels that are
not fields at all.

Every row was read from the source, not from a summary. Where a row is a
judgement rather than a reading, it says so.

The vocabulary is link:release-rule.md[the release rule]'s: **released**,
**private to a seat**, **host-only**. And one addition this enumeration forced:

**Host-only, determinable.** A host-only field that is a function of released
data carries no information beyond the released channel — it is a redundant
copy, not an extra channel. A host-only field that is *not* such a function is
a channel, and must be either never observed or deliberately released. This
distinction is the whole value of the table: it sorts `rations` (harmless)
from `len_checks` (a scenario switch that must never be faced).

== 1. `Session` — every field

`Session` has nine fields and two `Resident`s. Nothing else exists.

[cols="2,3,2,4",options="header"]
|===
| Field | Decided by | Class | Notes

| `phase`
| `kernel::advance(phase, r0.ready, r1.ready)`
| **released**
| Printed as Morning/Afternoon/Night/Lights out on both pages. Advances only
  when *both* are ready — so the transition is observable, and correctly so:
  both `ready` flags are consumed by a released field at the same instant. A
  one-vote advance would let one seat's readiness be observed by the other;
  that is `advance`'s second `ensures`, and the mutant `leak-control` does
  *not* test.

| `cups`
| `Action::Cups` (Margaret only)
| **released**
| Serving hatch text on both pages. Whether Margaret laid cups out is public
  furniture, not a private act.

| `rations`
| `kernel::brew`
| **host-only, determinable**
| Starts at 1, decremented at most once. `shared.tea` is exactly
  `rations == 0`, so the page already carries all of it. Harness only.

| `key`
| `Hidden(spot)` → `Pocket(seat)` → `InLock`
| **mixed — see §2**
| Three variants with three different owners. The single most important row.

| `board`
| `Pin` / `Remove`
| **two-channel — see §3**
| Presence is released; content is not.

| `voices`
| `Pin`
| **private (nobody's)**
| The pair of reports. No page field reads it; seats reach it only through
  `Listen`, which copies it into `heard`. It is the scenario's ground truth.

| `len_checks`
| `Opening`
| **must never be faced**
| A scenario switch. Observable only through `ask`, which is the designed
  disclosure. Note `voices.len.ticket` carries the same information inside the
  session and is reachable by `sighting_count` — host-only, and documented as
  "neither an independence test nor permission to send this count to the seat".

| `journal`
| accepted `Request`s
| **host-only, not determinable — see §4**
| Its *length* is the ticket that gives sightings their identity, and it also
  drives the cursor. The field is not released; the count is almost released
  and must not be.

| `residents[1 - seat]`
| —
| **private to that seat**
| See §2. The only cross-resident read in the whole crate is
  `residents[0].ready`/`residents[1].ready` at the phase advance.
|===

== 2. `Resident` — every field, per seat

Read from the perspective of seat `s`; "the other" is the resident not `s`.

[cols="2,3,2,4",options="header"]
|===
| Field | Read by `view()` as | Class | Notes

| `room`
| `cognition.room`
| **private to `s`**
| Also gates `offers` and the "Jean and Len are by the radiator" line. Speaking
  while in the dayroom likewise discloses a *presence*. Both are `s`'s own act,
  so this is disclosure by action (R4), not inference.

| `recall`
| `cognition.recall`
| **private to `s`**
| Opening data. Never another seat's.

| `search`
| `cognition.last_search`, and `found()` in `offers`
| **private to `s`**
| A `Sighting` with a ticket. `last_search` exposes `finding` only; the ticket
  is dropped, which is why this is not a count channel.

| `read`
| `cognition.last_read`
| **private to `s`**
| A copy of `board` at the time of reading. Deliberately stale-able: entry 02
  wants a reader to be able to hold a note the board no longer carries.

| `heard`
| `cognition.voices`
| **private to `s`**
| A copy of `voices` at the time of listening.

| `len_answer`
| `cognition.len_answer`
| **private to `s`**
| `Option<bool>`. Cleared on `Listen` — "listening again retires the old
  answer" (R4, in time).

| `ready`
| `view.ready`
| **private to `s`**, with a released consequence
| The flag itself is private; its *effect* is the phase advance, which is
  released. This is the one place the table has to say "private, and that is
  fine" — see §5.

| `accepted`
| `view.next = accepted + 1`
| **private to `s`**
| Per-seat numbering is what keeps a private action from leaving a public gap
  in the other seat's cursor. `leak-control` mutates precisely this expression.

| `last`
| not read by `view()`
| **private to `s`**
| Only used for `AlreadyApplied`. Note the receipt for a retry is `R` in the
  worker protocol, distinct from `A` — see §4.
|===

**`key`, spelled out**, because it is the row people get wrong:

[cols="2,2,4",options="header"]
|===
| Variant | Observed by | How

| `Hidden(spot)`
| nobody, except by looking
| `Look` returns `Found`/`Empty` for that spot only. A seat cannot learn the
  spot without inspecting it.

| `Pocket(s)`
| `s` only
| `cognition.pocket` is `key == Pocket(seat)` — the seat's own pocket. The
  other seat sees `pocket: false` and cannot distinguish "hidden" from "in
  the other's pocket". That conflation is correct: it is exactly what a
  resident may not know.

| `InLock`
| both
| `shared.open` is `key == InLock`. Unlocking is a public act.
|===

== 3. Two fields that carry two channels at once

A single field can be released for one question and private for another. The
table above would be misleading if it forced one label.

**`board`.** *Is there a scrap pinned up?* is released — both pages print "A
scrap of paper is pinned up" or "The board is bare", gated on being in the
dayroom. *What does the scrap say?* is not released at all: it reaches a seat
only through `Read`. So `board.is_some()` is released, `board`'s content is
private-to-the-reader, and pinning is a disclosure by action.

**`voices`.** Not released in any part. Its two sightings have separate
tickets; their equality is what `ask` discloses, to the asker only.

== 4. Channels that are not fields

This is where the enumeration earns its keep. R2 quantifies over values, but
the protocol can carry a value without any field carrying it.

[cols="2,3,3",options="header"]
|===
| Channel | What it can disclose | Status

| **The receipt**
| `A` (applied) / `R` (retry) / `V` (view) / `X` (rejected)
| `R` is returned when a seat retries its own last command. It depends on that
  seat's `last` and `accepted`, both private to the seat asking. **Sound**, but
  only because the check is `number == actor.accepted && actor.last == action`.
  If it ever consulted the journal, a retry would confirm another seat's action.

| **Rejection**
| `OutOfOrder` vs `Unavailable`
| `Unavailable` means "not currently offered", and `offers` reads only own
  cognition plus released state. **Sound today.** It is also a live channel:
  the day `offers` consults anything private to the other seat, a greyed-out
  button becomes a key detector — which is why `offers` takes no `&Session`.

| **The cursor**
| `next`
| Per-seat. **Sound**, and the tested case.

| **Journal length as a ticket**
| `sighting_count(seat)`
| Host-only function, documented as not for release. **Sound only while that
  documentation holds** — it is one `pub` away from a leak.

| **Timing**
| When a page arrives
| Not modelled in Rust and **not currently a channel**, because the worker is
  request/response with no push. It becomes one the moment anything is pushed.

| **Elixir crash reports and process state**
| `state.log` (the accepted packets)
| `format_status/1` replaces `:state` and `:message` with `:private` and the
  log with `[]`. **Sound, and worth noting as a deliberate decision** — a
  crash report is an observation, and this is the one place that is handled.

| **Elixir reconnect cost**
| A dead worker re-replays the log before the next page
| `Worker.open` replays every accepted packet and discards the pages. A
  reconnect therefore takes longer the more has been done — by *either*
  seat. That timing is observable by the reconnecting seat and is **a channel
  that no field owns.** Whether it discloses anything actionable is a
  judgement: it reveals how much has happened, not what.
|===

== 5. The one place the table says "private, and that is fine"

`ready` is private, and both flags feed a released field. Read literally, R2
forbids another seat's `ready` from changing my page — and it does not, because
`phase` only moves when *both* are true, and when it moves it moves for both,
visibly. The information a seat gains is "the other resident is also ready",
and it gains it at the same instant it gains "the shift advanced", which is
released.

The failure mode this row guards against is the obvious one: making `ready`
advance the phase on one vote. Then my page changes when you are ready, before
the clock does, and I have observed your private state. `kernel::advance`'s
mutant in `verification/creusot/check.sh` is exactly this, and the Creusot gate
refuses it. It is **not** covered by `leak-control`, which mutates only the
cursor, and an attempt to add a shell control for it was withdrawn (§9.1). The
coverage of this row is solver-only; the shell side is open.

== 6. The audit result that matters

**No offered action depends on another seat's private state.**

Read `offers(seat, ready, shared, mind)`: it takes no `&Session` at all, and
every branch reads own `mind`, released `shared`, or the seat's identity. The
comment in `view.rs` says why — "even a greyed-out button must not be a key
detector" — and the type signature enforces it. This is the strongest thing the
enumeration found, and it is structural rather than tested.

**Page isolation is one indexing expression.** `view()` contains exactly one
`self.residents[…]`, always `[seat as usize]`. The only cross-resident read in
the crate is the phase advance at `apply`. So the *fields* are well isolated;
what §4 lists is where the remaining risk lives.

== 7. Where this table could be wrong

Stated so it can be attacked rather than trusted.

1. **`journal` is not fully determinable from released data**, and that is the
   row I am least comfortable with. A seat knows its own accepted count; the
   journal's length is the sum of both. Nothing in a page exposes it, but
   ticket identity is derived from it, and `sighting_count` returns a function
   of it. The claim "not released" rests on one doc comment, not on a test.
2. **Timing on reconnect (§4, last row)** is a judgement about exploitability,
   not a measurement. Nobody has measured the replay cost.
3. **`len_checks`** is marked "must never be faced" on the strength of the
   console's `ask` path. Note that PR #16's `--frames` stream makes this row
   sharper: the frame test asserts that four paired histories emit identical
   resident streams *before* the question, which is R3 evidence for this field
   specifically — the first such evidence for any row in this table. If any future action reads `len_checks` directly —
   rather than through `voices` — it becomes facable. Nothing currently does.
4. **The private set is enumerated for `Session` only.** The Elixir session's
   `state.seats` (seat keys) and `state.options` are outside it, and the
   `format_status` redaction covers `:state` but would not cover a key passed
   in an error tuple.
5. Every row is a reading of today's source. The table is a claim about a
   commit, not about a design.

== 8. What this changes in the rule

Nothing in R1–R5 has to change. Two things are added by doing the enumeration:

- **The determinability distinction** (§2 preamble) belongs in the rule's
  vocabulary, because without it `rations` looks like a channel and `len_checks`
  looks harmless.
- **R2 should be read as quantified over §4 as well as §2 and §3.** A protocol
  observation is an observation; the rule already said so in its definition of
  "observed", and the enumeration shows the definition was not decoration.

== 9. Next

The enumeration makes §8.2 of the release rule cheaper: there is now a list to
mutate, one row at a time. Cheapest first:

1. **`ready` two-vote** — _attempted, withdrawn_. A console test and a
   `check.sh ready-control` were written, wired into CI, and failed to go green
   across four runs. Rust was never available here, so the only feedback was a
   red job whose log this environment cannot retrieve; the failure could not be
   told apart from a compile error, and `main` carried it for hours. Both were
   reverted. **The gap is still open, and it is named**: the prover refuses the
   one-vote mutant, no shell control tests it. Restoring it needs someone with a
   Rust toolchain. The semantics to preserve: resigning after an advance clears
   both flags, so one vote moves the clock, and `d ready` then `d` must still
   print `Morning`.
2. **The journal-length row.** Write a test that fails if any page field is a
   function of `journal.len()` other than `accepted`.
3. **Timing.** Either measure it and record the number, or state that reconnect
   latency is out of scope for the release rule. Silence is the worst option.
