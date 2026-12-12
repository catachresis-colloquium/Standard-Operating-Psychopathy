# Ward 4 on a screen — a proposal, not a build

**Status: proposal and a working pixels renderer for the *reference* prototype.
No ward renderer is implemented. This document records what exists, what is
cheap, what is not, and the one design question that must be settled first.**

The request was: show the actions instead of describing them, in a blocky
8-bit style, and "is that trivial once Bevy joins in?"

Short answer: **the pixels are cheap; the thing that actually hurts is the
camera.** Bevy is the wrong first step, and it is not free.

## 1. What is already here

Two separate builds, and it matters which one is being drawn.

| Build | Language | Can it be drawn yet? |
| --- | --- | --- |
| *No tea left* (`crates/sop-ward`) | Rust, no dependencies | **Not by a browser.** No wasm target, no crates. |
| Sektor 4 browser prototype | JS, `<canvas>`, already 8-bit-ish | Yes — and it has a renderer. |

The ward's `Session` is the authoritative rules engine, and it is
deliberately dependency-free (`cargo run --locked --offline`, "no crates to
fetch"). Bevy is a large dependency tree. Adding it means either accepting a
vendored `Cargo.lock` or re-drawing the rules boundary — neither is trivial.

The ward's state is also very small: two residents, two rooms, one key, one
board, one tray, one phase. That is the good news. It is a board game, and
board games are the easiest thing in the world to draw.

## 2. The hard part is not the sprites

> **A picture is a projection, and every projection can leak.**

This repository's entire thesis is that a seat may only observe what the
release policy permits (`verification/pantry`, `docs/theory-of-mind.md`). A
renderer is a new release channel, and a graphical one is *much* richer than
a text one. Concretely, a naive drawing of the ward leaks immediately:

- **Who is where.** Text says "Jean and Len are by the radiator" only in the
  dayroom. Drawing both residents on a shared map, from one seat, tells
  Margaret that Dennis is in the kitchen — which her `View` may not say.
- **Pose and timing.** An avatar that turns toward a drawer, or pauses, is an
  observation. At 60 fps, an animation is thousands of observations per
  second, most of them unintended.
- **The key.** A drawn key must not appear in a spot the seat has not looked
  at, and must not appear *absent* from a spot either — absence is
  information.
- **Sound and cursor.** Already flagged in journal entry 03: tone, timestamps,
  reconnect fields and cursors are all observations. A frame number is a
  cursor.

So the first artefact is not a sprite sheet. It is a **sentence in
`docs/`: what may a rendered seat see?** The console renderer in
`crates/sop-ward/src/main.rs` is already written to that discipline — it
takes a `&View` and cannot reach the log, the other resident or the key.
A graphical renderer must be handed the same `&View` and nothing else, and
the `leak-control` check should be extended to compare **frames**, not
console bytes, for a two-history pair.

This is also the interesting research content. Almost nobody can show a
*rendered* seat that provably cannot see the other player. If it is done
here, it should be done on purpose.

## 3. Three routes, cheapest first

### (a) Cards on a table — a web `<canvas>`, ~a day

Draw one seat's `View` as blocks: a pantry door, a tin, a drawer, a notice
board, a tray, two speech bubbles for Jean and Len, a little figure for
"you". Everything is a rounded rectangle and a text label at 4× scale. No
sprite art, no engine, no wasm.

This is genuinely trivial, and it would already answer "we cannot model it
from text" — because the thing that is hard to model is *spatial*: which
object is where, and what you have and have not looked at. A blocky plan view
of two rooms does that.

It runs in a browser on any machine, including this sandbox, and can be
checked by the existing jsdom harness idea (`tools/dom_test.js` already
stubs a canvas context).

**Cost:** one file, no dependencies. **Leak risk:** low, because you draw
one seat at a time and never a shared map.

### (b) A recording player — an SVG/ASCII trace of a real session

Take the existing `--demo` output or the author `tick` records and render a
*scrubber*: step through accepted commands, see each seat's page and the
public readout side by side. Still blocks, still 2D, still generated from
`View`s that already exist.

**Cost:** half a day, and it is the most useful *design* tool of the three,
because it makes the one-world-two-pages claim visible. **Leak risk:** none —
it is an author tool, and the boundary is the same as UMS's.

### (c) Bevy — weeks, and it changes the repo's shape

Bevy is a good engine, but for this it is all cost and no benefit until
there is art, animation and a camera to justify it. Specifically:

- It is a heavyweight dependency in a repository that currently builds with
  `--offline` and no crates.
- It is not a rendering-only choice: it wants to own the app loop, the
  scheduling, and the data layout (`ECS`). The ward's rules are a single
  authoritative `Session` — deliberately not an ECS — and journal entry 05
  is about keeping that authority single.
- A Bevy client would need the rules to run *elsewhere* (the OTP session
  already exists) or be compiled to wasm. Neither is a weekend.
- The renderer would have to be designed against the release rule anyway, so
  (a) is not throwaway work: it is the leak test that a Bevy version would
  still have to pass.

`docs/hand-offs.md` already defers "one-seat Bevy views" to milestone **M2**
in the design journal. That ordering is right.

## 4. What I actually built

The ward cannot be drawn in a browser from here: no Rust toolchain is
available in this environment, `static.rust-lang.org` is unreachable, and the
crates are not vendored. So rather than sketch pixels that cannot run, I
added a **working 8-bit renderer for the reference prototype** (Sektor 4) and
diagnosed what it can and cannot show.

Two ways to look at it:

- `npm run serve`, then open `/tools/iso.html` — the live version, which
  loads the real `config.js` and `world.js` and regenerates the bunker on `g`.
- `node tools/iso_preview.js` writes `tools/iso.standalone.html`, a single
  file with everything inlined, which opens from disk with no server. It is
  generated, so it is git-ignored and not reviewed as source.

Both are checked by `node tools/iso_test.js` (`npm test`): it boots the page
in jsdom with a recording canvas, requires a plausible number of polygons,
and asserts that a redraw mutates no world state — a renderer, not a client.
That test cannot tell whether the picture is *right*, only that it drew and
did not touch the simulation.

**What it demonstrates:** the *style* is indeed trivial — isometric blocks
are a polygon loop and a palette. What is not trivial is what to draw for the
ward, which is §2.

**Camera note.** The whole 34×22 grid is 1,344 px wide isometrically and
mostly solid rock, so the renderer frames the *carved* space instead
(792×420 for the starter layout) and lets you pan. The ward will have the
same problem in reverse: a really big view of two rooms would show things a
seat has not earned.

**What it is not:** a ward renderer, a game client, or evidence that the ward
can be drawn. It has no connection to `Session`, and it must not be pointed
at one until the §2 sentence exists. The legend says so on the page, and
`iso_test.js` fails if that disclaimer is removed.

## 5. The recommended order

1. **Write the release sentence** for a rendered seat. One page. What may be
   seen: rooms, own position, objects the seat has personally inspected,
   public readout. What may not: the other resident's position unless it is
   in `Shared`, the other resident's private objects, the key, any frame
   counter that reveals history.
2. **Build (a)** against that sentence, fed by a *fixture* of `View`s
   exported from the Rust side (a small `--frames` flag writing one JSON
   per accepted command). Fixture first, live session later.
3. **Extend `leak-control`** to compare rendered frames for the two-history
   pair. This is the check that makes the picture trustworthy, and it is the
   part worth publishing.
4. Only then discuss an engine, and ask what the engine is for. If the answer
   is "camera, lighting, animation", Bevy may be right. If the answer is "we
   want to see where things are", it is a canvas and a palette — which is
   what `tools/iso.html` already is, in about 300 lines.

**One concrete argument for the canvas over an engine, specific to this
repo:** the ward's rules are one authoritative `Session`, and journal entry
05 exists to keep that authority single. An ECS wants to own the state and
the loop. Serving a `View` to a dumb renderer preserves the boundary; an
engine client slowly absorbs it. Whatever the engine, the renderer should
receive a page, never a session.

## 6. A note on "8-bit"

Worth deciding deliberately, because it interacts with §2. Low-resolution
pixel art *hides* detail, which is good for a renderer that must not leak.
But 8-bit also implies *animation and sound*, which are the leakiest
channels. A still, blocky plan view with clear labels is both cheaper and
safer than an animated sprite scene. Start still.

## 7. The ceiling, demonstrated

`tools/ward4.html` is the answer to "how graphical can we get today", built
with no engine, no build step and no dependencies. It draws three spaces on
one lattice — **Ward 4** (hand-authored interior furniture: a serving hatch,
a closed door, a radiator, a noticeboard, a trolley, two fluorescents),
**the street outside** (a lit ward block, a canopy, one street lamp, rain and
wet ground, a night tint), and **Sektor 4**, built from the real
`SOP.World` tiles and devices.

It also revives and extends the three promises this file sets out in §4.
Per frame it gives you today:

| Capability | Status |
| --- | --- |
| Height and occlusion | every cell is a prism; painter order by depth |
| Sliding door | a door cell that opens by height, not by texture swap |
| Walkers | a blocky figure with alternating legs, a shadow and a carried object |
| Dynamic light | lamps, a street lamp, lit windows, and a hand torch that follows the subject |
| **Fog as a projection** | `lightAt(cell, seat)` decides brightness, and the fog is drawn *from* that |
| **Three seats over one scene** | `S` cycles patient → staff → author, and the picture and panel change with it |
| Weather and time | rain with reflections, dust motes, morning/afternoon/night tints |
| Screen feel | vignette, pixel-font labels, letterboxed HUD, drag to pan, wheel to zoom |

**The point worth keeping** is not the number of gradients. It is that the
lighting function *is* the privacy rule. A patient sees a smaller, dimmer
ward than staff do, and the same `lightAt` call that dims a far room is the
one that would enforce "you have not been there yet". That is a rendering
architecture in which the leak check (§2, §5) is one function, not a review
of every draw call.

**What it still is not.** The ward interior is invented furniture, not the
Rust rules. Nothing reads a `Session`, and `tools/ward4_test.js` fails if the
page's *code* mentions one. The private panel at bottom right is a mock, to
show where a real one would sit. There is no animation of other residents,
because their positions are exactly what a seat may not see.

### What each further step actually costs

| Step | Effort | What it buys | What it costs |
| --- | --- | --- | --- |
| **A. `--frames` in the Rust console** — one JSON `View` per accepted command | ~20 lines, an afternoon of review | real pages to draw from; the only step that touches the rules | a small new output format in the trusted console |
| **B. Draw one seat from fixtures** | days | the actual game, in blocks, leak-safe by construction | authoring art for ten rooms; fixture plumbing |
| **C. Frame-level `leak-control`** | days | published evidence that the *picture* obeys the release rule | a second asserting test harness over images |
| **D. Lighting as the privacy mechanism** | weeks | one function to audit instead of every draw call | a light model that must be justified, not just tuned |
| **E. Bevy** | weeks–months | cameras, animation, post, scale | a large dependency in an `--offline` repo; an ECS that wants to own the loop that journal entry 05 keeps single |

The honest ordering is A → B → C, and D only if B convinces you the picture
is worth the audit. E should wait until something in the game *needs* a
camera. Nothing in the current design does.
