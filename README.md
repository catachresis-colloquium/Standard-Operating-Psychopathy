# Standard Operating Psychopathy: The First Week at St Gabriel’s

![Pixel-art view of St Gabriel's at dusk, with warm light spilling from the hospital entrance](docs/media/st-gabriels-hero.png)

*St Gabriel's loading-hub artwork, showing the intended mood for the game.*

Ward 4. The tea trolley hasn’t come. There’s no answer from the nurses’
station. Margaret remembers where the staff kept the pantry key. Dennis
knows how to work the urn. What happens when the note on the corkboard is
still there, but the key isn’t?

## Start St Gabriel’s

On Linux/X11 run `./sop` to open the offline Gossamer hub after building.
Press **S** or choose **Play / continue first shift**. Closing the game normally
saves and reopens the menu. Close the menu to quit. **C** opens character
dossiers, **I** opens the two-pocket inventory and **V** plays the short
visitor story. These are session previews. They cannot read or change a
native save. Open [the standalone HTML](tools/st-gabriels.html) locally
for the same preview without native launch.

For the direct route run **`./sop-playtest`** or **`./sop --playtest`**.
Both skip the host and start the current Rust First Shift, using the same
profile as the menu. Escape saves and exits. In a checkout only Rust 1.89+
and the parish dependencies are needed for direct play. While the scout
is outside, follow Dennis or Margaret with F2 or F3, use W to walk across
the ward and F1 to return to the scout.

### Build the menu

Install Zig 0.15.2, pkg-config, GTK 3 and WebKitGTK 4.1 development packages.
Set `GOSSAMER_SRC` to a checkout of
[Gossamer at 9980e94](https://github.com/metadatastician/gossamer/tree/9980e940cba28358b875131e5a9b9d6175a71db3).

```sh
(cd "$GOSSAMER_SRC/src/interface/ffi" && zig build -Dcpu=baseline)
tools/build-sop.sh
./sop
```

The host embeds the HTML. Rebuild after editing it. The window accepts a
single user-initiated launch action and exits with status 42. The wrapper
then runs the same direct shortcut. There is no local web server, game
command string from the page or shared Gossamer IPC channel. The native
game uses its own X11 window. Rebuilding the host is unnecessary when
iterating on the Rust game. Run `tools/sop_launcher_test.sh` and, with the
repository's Bun dependencies installed, `bun tools/sop_hub_test.js`
to exercise the shortcuts and preview without a desktop.

The other builds run locally from the repository root.

- Play SOP’s first morning at St Gabriel’s in your terminal. [Play No tea left](#play-no-tea-left)
- Manage a bunker in the German-language browser prototype. [Play Sektor 4](#play-sektor-4)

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

### Play the first household shift

The native Linux/X11 playtest starts at St Gabriel’s dayroom. Dennis puts the urn on. Ask Margaret to keep a resident company or help Dennis first, then take the scout to Sam’s for the tea. Travel and waiting move the household clock. Escape saves the whole shift, including an incident in progress.

```sh
cargo run --locked --manifest-path crates/sop-parish/Cargo.toml -- --first-shift
```

See the [shift controls and handover](crates/sop-parish/README.md#first-household-shift).

### Play the side-on cutaway

With Rust 1.99.1 and Linux/X11, the optional desktop rehearsal follows Dennis between the dayroom and kitchen. From the repository root, provision the standalone display dependencies once, then launch:

```sh
cargo fetch --locked --manifest-path crates/sop-cutaway/Cargo.toml
tools/run-ward-cutaway.sh
```

Press **W** to walk, **S** to search the biscuit tin when offered, and **T** to take the key after finding it. Escape closes the window and Rust session. The room drawing stays fixed during the search. Dennis’s own memory and available controls change below it. The window uses Bevy App/ECS with a software framebuffer on X11. The local Rust child binds Dennis and sends one released seat frame per request. The console and OTP v1 paths keep their existing interfaces.

In the dayroom, **E** takes Dennis through the entrance onto the grounds.
Use the arrow keys to move and **P** to switch between plan and isometric
views. Return to the ochre entrance and press **E** to reach the same dayroom
and ward session. The grounds are an authored map local to the cutaway.
The parish scout and first household shift use their own launchers and saves.

For a display-free replay through the same worker, controls and renderer,
`tools/run-ward-cutaway.sh --replay e right p left e > dayroom.ppm` writes
the final frame. Omit the last `e` to see the exterior threshold in isometric view.

To replay the projection and pixel tests:

```sh
cargo build --locked --offline --bin sop-ward --target-dir target
cargo test --locked --offline --manifest-path crates/sop-cutaway/Cargo.toml
```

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

## Try the live kitchen (local prototype)

On Linux, run `cargo run --locked --offline -- --live-kitchen` and open the
private link it shows on the terminal in a browser on the same machine. The
bearer secret is deliberately kept out of stdout so redirected logs do not
capture it; launchers receive it through a private FIFO/file instead. Search the biscuit
tin, take the key if you found it, and unlock the pantry. Stop with Ctrl+C.
Keep the link private. This is an opt-in loopback-only Dennis rehearsal, not
a LAN game, a second player, a recording, or a change to the OTP v1 port.
For the alternative opening, add `--drawer` when starting a fresh rehearsal.

### Open the kitchen in Gossamer (optional Linux desktop shell)

Build the Rust binary offline as above. Separately build the GTK/WebKitGTK
Gossamer native library from `9980e940cba28358b875131e5a9b9d6175a71db3`
using Zig 0.15.2 and `-Dcpu=baseline` in its `src/interface/ffi` directory.
Set `GOSSAMER_SRC` to that checkout and compile the narrow host:

```bash
lib="$GOSSAMER_SRC/src/interface/ffi/zig-out/lib"
flags=$(pkg-config --cflags --libs gtk+-3.0 webkit2gtk-4.1 | sed 's/-pthread//g')
zig build-exe tools/ward_kitchen_gossamer.zig -O ReleaseSafe -mcpu=baseline \
  -lc -I "$GOSSAMER_SRC/src/interface" -L "$lib" -rpath "$lib" -lgossamer \
  $flags -femit-bin=target/debug/sop-kitchen-host
bash tools/run-ward-kitchen-gossamer.sh target/debug/sop-kitchen-host
```

Requires Linux, Bash 5.1+, GTK 3 and WebKitGTK 4.1. This runs the same
loopback rehearsal in a Gossamer window. Its native Transmute chooser offers
Text and Graphical over the same kitchen controls and Rust session, with no framework IPC,
watcher, shell integration or external navigation. The supervisor closes the
other process when either the window or the Rust session ends. It never
restarts the game. The console and the OTP v1 port remain independent.

To replay the native mode test on Linux, start a private X11 display with a
window manager and a session bus. With the AT-SPI registry, xdotool, and ImageMagick’s X11 capture tool installed, run from the repository root:

```bash
cargo run --locked --manifest-path verification/native-kitchen/Cargo.toml -- target/debug/sop-kitchen-host
```

The test drives Search, Take and Unlock by keyboard and chooses the two
native presentations through AT-SPI. It compares the pre-search scene
rectangle and visible document accessibility tree within each presentation.

## Play Sektor 4

From the repository root, run `bun run serve` with Bun 1.3.14. Open [Sektor 4](http://127.0.0.1:8000/sektor4/) and click **Schicht beginnen** to start your shift. The server binds to loopback and serves the game and its listed preview assets.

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
a Bevy client, or a seven-day campaign.

- [St Gabriel’s ultraplan](docs/ultraplan.md) — try the two saves, then see the route to two private screens and a playable week.
- [Design journal and milestones](docs/design-journal.md) — why the note is allowed to be wrong.
- [Private session protocol](verification/session/README.md) — Idris 2 contract, shared trace and limits.
- [Proof map and checks](verification/README.md) — what the maths establishes, and where it stops.
- [Authoring preview](verification/README.md#authoring-preview) — the same morning through Universal Modding Studio and Enaction.
- [Other minds: what is and is not claimed](docs/theory-of-mind.md) — the three meanings of *compresence*.
- [Drawing the ward](docs/rendering.md) — a renderer is a release channel; the pixels are the easy part.
- [The release rule](docs/release-rule.md) — one specification for what a seat may observe, and the four implementations that must answer to it.
- [The private set](docs/private-set.md) — every field of the session, decided; plus the channels that no field owns.
- [Aspects](docs/aspects.md) — which cross-cutting capabilities this repository wears, and where a proven invariant stops.
- [Sibling game findings](docs/reuse.md) · [Repository hand-offs](docs/hand-offs.md).
- [Original transition audit](docs/transition-audit.md) — historical baseline, before this slice and the St Gabriel’s name.

---

## Sektor 4 — browser prototype

The browser build lives in [`sektor4/`](sektor4/). [Launch instructions](#play-sektor-4).
With Bun, `bun run serve` serves the preview assets, so the game is at
`http://127.0.0.1:8000/sektor4/` and both views below are on the same port.

These graphics pages are also reachable under the root server at
`http://127.0.0.1:8000/tools/`. Neither changes the ward rules.

- `tools/iso.html` — a blocky isometric plan of the Sektor 4 grid. `bun
  tools/iso_preview.js` writes a single file that opens from disk.
- `tools/ward4.html` — the graphical ceiling as it stands: Ward 4 inside, the
  street outside and Sektor 4 on one lattice, with lighting, fog, weather and a
  seat switcher. `1` `2` `3` change space, `S` cycles patient/staff/author,
  drag to pan. It reads no session and no journal.
- `tools/ward_recording.html` — the real Rust morning as a still, one-seat
  recording with a text alternative. Under `bun run serve`, open
  `http://127.0.0.1:8000/tools/ward_recording.html`; the checked-in recording
  loads automatically. If opening the HTML directly, choose
  `crates/sop-ward/examples/dennis-recording.frames.jsonl`. It is an
  author/review tool containing later frames, not a player client.

See [rendering](docs/rendering.md) for what both pages are, and what a real
ward renderer would still have to solve.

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

The bunker’s tuning is in [`sektor4/config.js`](sektor4/config.js). `bun install --frozen-lockfile --ignore-scripts` followed by `bun run test`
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

---

![Rain across the brick wings of St Leonard of Noblac, with one amber window in the old chapel](docs/media/st-leonard-of-noblac.jpg)

*St Leonard of Noblac at dusk. Concept art for the prison.*

## Licence and authorship

Standard Operating Psychopathy is a joint work by **Joshua Jewell**
(taking the lead) and **Jonathan Jewell** (in reserve). Code is licensed
under MPL-2.0 and documents under CC-BY-SA-4.0; see [`LICENSE`](LICENSE)
and the canonical references in [`LICENSES/`](LICENSES/).
