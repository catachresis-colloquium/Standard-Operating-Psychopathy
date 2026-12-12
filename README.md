# Standard Operating Psychopathy: The First Week at St Gabriel’s

Ward 4. The tea trolley hasn’t come. There’s no answer from the nurses’
station. Margaret remembers where the staff kept the pantry key. Dennis
knows how to work the urn. What happens when the note on the corkboard is
still there, but the key isn’t?

The ward rules and local graphical prototype are Rust. Sektor 4 remains a separate legacy browser game. Start from the repository root.

- Play SOP’s first morning at St Gabriel’s in your terminal. [Play No tea left](#play-no-tea-left)
- Open the native Bevy site-and-cutaway prototype. [Run the ward surface](#run-the-ward-surface)
- Manage a bunker in the separate browser prototype. [Play Sektor 4](#play-sektor-4)

## Play No tea left

**No tea left** is the playable Day 1 rehearsal for Standard Operating Psychopathy.
You’ll need Rust 1.85 or newer. The build works offline once Rust is installed.

```sh
cargo run --locked --offline
```

If rustup reports `no default is configured`, run `rustup toolchain list`.
Pick an installed toolchain for Rust 1.85 or newer and name it explicitly.
For example, if the list shows `1.95.0-x86_64-unknown-linux-gnu`, run:

```sh
cargo +1.95.0 run --locked --offline
```

At the `>` prompt, enter `m` to see Margaret’s page or `d` to see Dennis’s.
To act, enter the resident’s letter followed by one of the actions on their
page. Try `m walk` and then `m tin` to have Margaret look behind the biscuit
tin. Enter `quit` to leave the game.

### A first morning

```text
m walk
m tin
m walk
m pin
d read
d listen
m walk
m take
d
d ask
```

Did Dennis’s page change when Margaret took the key? What did Len actually
see? Try `m unlock`, `m walk`, `m cups`, `d walk`, `d brew`. Each resident
can `ready` once per phase. Both votes at night end the day.
[Morning script](crates/sop-ward/examples/no-tea.txt) ·
[Rules and tests](crates/sop-ward/tests/ward.rs)

These commands play through scripted versions of the morning.

```sh
cargo run --locked --offline -- --demo              # a worked morning
cargo run --locked --offline -- --demo --len-checks # same words, different source
cargo run --locked --offline -- --demo --drawer     # an unreliable recollection
cargo run --locked --offline -- --frames d < examples/no-tea.txt # one-seat fixture JSON
```

## Run the ward surface

The first native graphic client is a Rust/Bevy prototype, separate from Sektor 4. It renders the hospital grounds and Ward 4 cutaway in top-down or isometric projection. It uses the real Rust `Session` as a trusted local harness and gives the drawing systems only the selected resident’s `View`; it is not a network client.

```sh
cargo run --manifest-path clients/ward-bevy/Cargo.toml
```

The first build downloads the pinned Bevy 0.16.1 dependency graph. Press **T** to switch projection, **E** at the site level to enter/leave the ward, and **1–9** to choose from the actions currently offered to Margaret. The dayroom/kitchen state, public pantry readout and Margaret’s own memories come from the Rust rules; the renderer never draws the hidden key location or another resident. The reciprocal doorway transition is part of the Pearlite/Creusot kernel contract. The optional solver check still needs the pinned Creusot and Why3 toolchain.

## Play Sektor 4

With Python 3 installed, start the local web server from the repository root.

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

If you have npm, `npm run serve` starts the same server. It serves the repository
root, so the game is at [http://127.0.0.1:8000/sektor4/](http://127.0.0.1:8000/sektor4/)
and the `/tools/` views below are reachable on the same port. Open the game address
in your browser and click **Schicht beginnen** to start your shift.

The server is bound to `127.0.0.1` on purpose: serving the repository root also
publishes `.git/` and `node_modules/`. Do not widen the bind unless you mean to.

Press `Space` to pause. Press `X` and click dirt to mark it for excavation,
or press `V` to switch to the wiring view. Stop the server with `Ctrl+C` in
the terminal where you started it. [Full controls](#controls)

## Run two local seats

```sh
cargo test --locked --offline
cargo build --locked --offline             # build the real port executable
cd server                                  # Elixir 1.18 / OTP 27 tested, no Hex deps
mix test --warnings-as-errors
iex -S mix
```

```elixir
{:ok, margaret, dennis} = Ward.open(len_checks: true)
{:ok, page} = Ward.view(dennis)
IO.puts(page)
{:applied, _} = Ward.act(margaret, 1, "walk")
{:retry, _} = Ward.act(margaret, 1, "walk")
{:ok, ^page} = Ward.view(dennis)
:ok = Ward.close(margaret, dennis)          # when finished, discard both seats
```

The trusted lobby hands each caller **only their handle**. The session orders
requests; Rust decides the rules. `Ward.view/1` returns a fresh personal page,
not the log. A dead Rust worker can be rebuilt from the live session’s private
journal. This is not persistence across a VM restart, network authentication,
or a networked Bevy client or seven-day campaign.

- [St Gabriel’s ultraplan](docs/ultraplan.md) — try the two saves, then see the route to two private screens and a playable week.
- [Design journal and milestones](docs/design-journal.md) — why the note is allowed to be wrong.
- [Proof map and checks](verification/README.md) — what the maths establishes, and where it stops.
- [Authoring preview](verification/README.md#authoring-preview) — the same morning through Universal Modding Studio and Enaction.
- [Other minds: what is and is not claimed](docs/theory-of-mind.md) — the three meanings of *compresence*.
- [Drawing the ward](docs/rendering.md) — a renderer is a release channel; the pixels are the easy part.
- [Sibling game findings](docs/reuse.md) · [Repository hand-offs](docs/hand-offs.md).
- [Original transition audit](docs/transition-audit.md) — historical baseline, before this slice and the St Gabriel’s name.

---

## Sektor 4 — browser prototype

The browser build lives in [`sektor4/`](sektor4/). [Launch instructions](#play-sektor-4).
With npm, `npm run serve` serves the repository root, so the game is at
`http://127.0.0.1:8000/sektor4/` and both views below are on the same port.

These graphics pages are also reachable under the root server at
`http://127.0.0.1:8000/tools/`. Neither changes the ward rules.

- `tools/iso.html` — a blocky isometric plan of the Sektor 4 grid. `node
  tools/iso_preview.js` writes a single file that opens from disk.
- `tools/ward4.html` — the graphical ceiling as it stands: Ward 4 inside, the
  street outside and Sektor 4 on one lattice, with lighting, fog, weather and a
  seat switcher. `1` `2` `3` change space, `S` cycles patient/staff/author,
  drag to pan. It reads no session and no journal.
- `tools/ward_recording.html` — the real Rust morning as a still, one-seat
  recording with a text alternative. Under `npm run serve`, open
  `http://127.0.0.1:8000/tools/ward_recording.html`; the checked-in recording
  loads automatically. If opening the HTML directly, choose
  `crates/sop-ward/examples/dennis-recording.frames.jsonl`. It is an
  author/review tool containing later frames, not a player client.

`tools/ward4.html` and `tools/ward_recording.html` are legacy/reference pages,
not the ward client. See [rendering](docs/rendering.md) for the Bevy client’s
release boundary and the work still open before networked play.

A post-apocalyptic bunker-management sim in the spirit of **Sheltered × Oxygen
Not Included × BoomTown**, skinned as an institutional surveillance terminal in the
aesthetic of the **Neue Deutsche Welle** — monochrome CRT amber, hard sans-serif
propaganda headers, and cold motorik audio.

You do not control the inmates directly. You manage the **grid** — power, air,
food, and excavation — while your subjects act on their own drives.

**v0.2 adds the surface.** Build a **Luftschleuse** (airlock) into the bunker
ceiling to send subjects on **expeditions** for Öl, Konserven and Schrott, and
to receive **Neuzugänge** (new subjects) — a powered **Funkturm** (radio tower)
doubles their arrival rate. Progress is persisted with **save / load**
(localStorage) plus a file export / import fallback.

---

### The fantasy

> Die Oberfläche ist erledigt. Sie überwachen Sektor 4.

The UI is diegetic: a rigid engineering monitor inside the bunker. Everything
is uppercase German institutional copy. The bottom strip is a looping
`DURCHSAGE` (announcement) ticker of NDW-flavored slogans.

### Systems

| System | What it does |
| --- | --- |
| **Conative Utility AI** | Each subject scores every possible action against its *Affective* state (Stress / Hunger / Erschöpfung / Argwohn / O₂-Mangel) and commits to the highest-scoring directive. No state machines. |
| **Blackboard** | Shared memory where dig orders, hazards, and electrical nodes are posted. Subjects read it to pick work. |
| **Power graph** | Devices are wired into components (Crosslink). Generation vs. draw decides whether a component is powered. Batteries buffer. |
| **Gas / O₂ diffusion** | A Laplacian spread over the grid. Digging can rupture gas pockets. Scrubbers clean. |
| **Ecology** | Farms grow rations from power. The generator burns **Öl** (dug up). Excavation yields caches of Beton / Metall / Rationen / Öl. |
| **Disasters** | Erdbeben break devices and spike stress. High-stress Pyromanes sabotage wiring. |
| **Surface** | The airlock is the only way out. An expedition sends one subject topside for a timer; they return with weighted loot and a chance of injury. New subjects arrive at the gate on their own schedule. |
| **Persistence** | Autosave every ~5 min, manual save/load, and JSON export/import of the whole Akte. |

### Traits

- **Pyromane** — triggers a psychotic break (cuts a wire) at very high stress.
- **Paranoid** — panics in darkness, needs light.
- **Befehlsfixiert** — digs harder, ignores warnings.
- **Schlafwandler** — sleeps anywhere.

### Controls

| Key / input | Action |
| --- | --- |
| `1–8`, `9`, `0` | Select a module to build |
| `Q` | Luftschleuse (airlock) — place on the ceiling row |
| `F` | Funkturm (radio tower) — doubles arrival rate |
| `W` | Build wall |
| `X` | Dig order (click dirt to mark) |
| `V` | Toggle Physical ↔ Crosslink |
| `E` | Toggle selected device on/off |
| `F5` | Save |
| `M` | Toggle audio |
| `Space` | Pause |
| `Esc` | Cancel placement |
| Click module in **Crosslink** twice | Wire / unwire two nodes (≤ 8 tiles) |
| Click the airlock | Open the expedition panel: pick a subject, send them topside |

### Device table

| Module | Watts | Role |
| --- | --- | --- |
| Tretbar-Dynamo | −60 | Hand-cranked power (a subject must work it) |
| Lampe | +12 | Light radius 4, suppresses dark-stress |
| Pritsche | 0 | Bed |
| Rationen-Ausgabe | +5 | Serves meals (needs power + rations) |
| Luft-Wäscher | +25 | Scrubs gas, emits O₂ |
| Notstromaggregat | −100 | Burns 1 Öl / 35 s |
| Schott | +10 | Door; blocks path while unpowered |
| Bewegungssensor | +5 | Can be coupled to a Schott |
| Akku-Block | 0 | Stores 2000 units of charge |
| Pilzfarm | +15 | Grows 1 ration / 30 s of power |
| Luftschleuse | 0 | Surface gate. One per sector, only on the ceiling row. Expedition + arrival point. |
| Funkturm | +30 | Broadcasts on all bands; halves the interval between new subjects. |

### Layout

```
sektor4/
  index.html      shell + HUD
  style.css       brutalist CRT theme
  config.js       all tuning constants & data
  world.js        grid, devices, power graph, gas diffusion, Blackboard
  ai.js           Conative Utility AI (drives, pathing, execution)
  render.js       Physical + Crosslink canvas layers
  ui.js           inspector, build menu, log, overlays
  main.js         loop, input, events, day cycle
  audio.js        cold-wave sequencer (WebAudio)
tools/
  smoke.js        headless simulation harness
  dom_test.js     jsdom boot/integration test
```

### Tuning

The bunker’s tuning is in [`sektor4/config.js`](sektor4/config.js). `npm install` followed by `npm test`
runs its stochastic headless simulation and DOM check. The harness now
prepares a reachable airlock landing instead of relying on a lucky dig.
See the [baseline audit](docs/transition-audit.md#evidence-to-preserve-before-porting)
for the original failures. To repeat the boarding regression, run
`node --random-seed=8 tools/smoke.js 9600`. These are not tests of the ward.

### NDW styling notes

- Palette: phosphor amber `#ffb000` on abyssal black `#050505`; alert red
  `#ff0033`; Crosslink cyan `#00ccff`.
- Typography: monospace body, `Arial Black` headers with wide letter-spacing.
- CRT scanlines + phosphor bloom overlay; hard edges, no border-radius.
- Audio: 4-on-the-floor kick, off-beat hats, sawtooth bassline ~126 BPM.
