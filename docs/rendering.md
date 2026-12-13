# Ward 4 on a screen — a proposal, not a build

## Current playable cutaway

Run `tools/run-ward-cutaway.sh` for the Bevy cutaway. Its changing ward
scene comes from Dennis's released frame in the separate Rust worker. At
the dayroom entrance, E crosses to the marked grounds cell (8, 6). Plan
and isometric views share that cell, the surrounding walls and Dennis's
position. The grounds show authored tiles and local movement. Ward keys
resume when Dennis comes back through the same entrance. The proposal
below records the earlier design discussion. [Play instructions](../README.md#play-the-side-on-cutaway)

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

The [ultraplan](ultraplan.md#the-interrupted-morning) puts the engine
decision after a playable M2 test, not on the path to a first picture.

## 4. What I actually built

The isometric and ceiling demos began as **reference renderers for Sektor 4**:
there was no Rust toolchain available in the original environment and the
crates were not vendored. They remain useful working drawings, but not ward
views. F2 now adds a separate **still recording viewer** for the Rust ward in
[`tools/ward_recording.html`](../tools/ward_recording.html). It draws the
checked single-seat fixture; it is not a live client. F3 still needs a real
browser pixel and accessibility audit.

Two ways to look at it:

- Open `tools/iso.html` from disk — it loads `config.js` and `world.js`
  from `sektor4/` and regenerates the bunker on `g`. `bun run serve`
  serves the bunker directory alone, not the tools.
- `bun tools/iso_preview.js` writes `tools/iso.standalone.html`, a single
  file with everything inlined, which opens from disk with no server. It is
  generated, so it is git-ignored and not reviewed as source.

Both are checked by `bun tools/iso_test.js` (`bun run test`): it boots the page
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

**What the Sektor 4 renderer is not:** a ward renderer, a game client, or
evidence of player privacy. It has no connection to `Session`. The separate
ward recording viewer consumes checked `View` fixtures and warns that its
future frames are author/review material. It does not yet connect to a live
session or establish pixel-level privacy. `iso_test.js` keeps the reference
demo’s disclaimer in place.

## 5. The recommended order

### Resident screen rule

**Proposed for the two-room morning.** Given the same starting page, permitted
updates, own requests and local display settings, a resident must receive the
same sequence of responses and see the same scene. **A private action that
changes nothing the resident may observe must not itself trigger an update.**

| Occasion | Allowed | Not allowed |
| --- | --- | --- |
| Entry or reconnect | One current [resident view](../crates/sop-ward/src/view.rs), including own next request number and ready state. | Catch-up log, other seat, scenario switches, elapsed command count or author mode. |
| Looking at the room | Fixed layout, own room, shared phase, lock, cups and tea. The board’s occupancy is visible only in the dayroom. | Another resident’s movements or pockets, an unsearched key or an indication that it is missing. |
| Remembering | Own recall, last search, note read, voices heard, Len’s answer if obtained, own pocket, tone and offered actions. Keep past observations in the past tense. | A live inventory disguised as memory. Neither the last search nor a `take` control disappears merely because the other seat takes the key. |
| A request from this resident | The resident’s own result, retry or refusal. An explicit request can deserve a reply even when its page is unchanged. | A global sequence, private cause, witness ID or indication of somebody else’s failed attempt. |
| The other resident acts | Send a change the recipient can perceive, e.g. unlocking the pantry or pinning a scrap in sight. Otherwise send nothing. | An identical extra message, sound, focus change, cursor gap or animation triggered by a silent move. |

The host makes the release decision. A renderer gets only the resulting
page and the resident’s own response, plus static assets and local controls.
It may repaint locally. A privileged recording can count every command; a
player stream cannot. Compare the **actual ordered output before removing
any duplicates**, including controls and accessible text, in the
[two-save experiment](ultraplan.md#the-two-saves). This does not address
network timing. Review the shared readout again before anybody goes outside.

### Build order

1. The resident rule and private/public paired cases are written down.
2. **Done: export one seat** with `--frames m|d`. `verification/check.sh
   leak-control` now catches a deliberately duplicated, redacted page as well
   as a changed cursor. These are ordered JSON releases, not screenshots.
3. **Next: draw (a)** from these real one-seat recordings. Fixture first, live
   session later.
4. **Still open: extend `leak-control`** to compare rendered frames for the
   two-history pair: actual drawing instructions, accessible text and pixels.
   This is the check that makes the picture trustworthy, and the part worth
   publishing.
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

**The point worth keeping** is the way a single lighting function can
express a difference of viewpoint. In this demo a patient sees a smaller,
dimmer ward than staff do. **Lighting is not an access boundary.** A real
player must not receive the hidden room contents in the first place.
Use `lightAt` on permitted data only, after the release decision in §5.

**What it still is not.** The ward interior is invented furniture, not the
Rust rules. Nothing reads a `Session`, and `tools/ward4_test.js` fails if the
page's *code* mentions one. The private panel at bottom right is a mock, to
show where a real one would sit. There is no animation of other residents,
because their positions are exactly what a seat may not see.

### What each further step actually costs

| Step | Effort | What it buys | What it costs |
| --- | --- | --- | --- |
| **A. `--frames` in the Rust console** — one seat, explicit releases | done, Rust tests and mutation gate | real pages to draw from | a versioned output format maintained separately from OTP |
| **B. Draw one seat from fixtures** | days | a recording of the real morning in blocks | two rooms, accessible labels and fixture plumbing |
| **C. Frame-level `leak-control`** | days | published evidence that the *picture* obeys the release rule | a second asserting test harness over images |
| **D. Lighting as a cue** | weeks | a legible difference of viewpoint | a light model and checks against the permitted view |
| **E. Bevy** | weeks–months | cameras, animation, post, scale | a large dependency in an `--offline` repo; an ECS that wants to own the loop that journal entry 05 keeps single |

The honest ordering is A → B → C, and D only if B convinces you the picture
is worth the audit. E should wait until something in the game *needs* a
camera. Nothing in the current design does.
