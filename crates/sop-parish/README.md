# St Gabriel's parish survey

A native Rust field map for one local scout. From the repository root:

```sh
cd crates/sop-parish
cargo fetch --locked
cargo run --locked --offline
```

The interactive window requires a desktop (X11 on Linux). The standalone manifest and lockfile keep the ward workspace's offline dependency graph intact. Start at the Ward 4 dayroom bench. Press E or click the green door to approach it, then press E or click it again to step outside at St Gabriel's Gate (0,0). Click an adjacent hex to walk. Sam's Mini-Market (1,0) is one hex east. Click the gate hex to walk home, then press E or click the occupied gate hex to enter the ward. Click the bench to return to the dayroom. The same scout carries their surveyed hexes and pencil strokes across every crossing. The ward's field book displays both. Right-drag or use arrows to pan, use the wheel or +/- for 45–260% zoom, and C to centre on the scout. The wheel anchors zoom under the pointer.

P toggles printed geography, O toggles this scout's observations, and K toggles visible pencil marks. Shift-left-drag across the sheet to scrawl. Zoom, pan and toggle layers to check the stroke against a landmark. S saves ink to `parish-local-scout.ink` in the current directory; X clears live ink and L restores the saved sheet. Save after clearing to persist an empty sketch. Closing the window or pressing Escape saves the location (including the side of the gate), exact observed hexes and ordered pencil strokes. Reopening centres the camera on the restored scout. The save is local to the OS user, at `$XDG_STATE_HOME/st-gabriels-parish/scout.save` or `~/.local/state/st-gabriels-parish/scout.save`. No startup choice is needed. The existing S/L controls still export and import a separate ink-only file. A malformed or newer save is preserved and reported. One running window owns the profile until it closes. Escape closes the window.

```sh
cargo test --locked --offline
cargo run --locked --offline -- --render survey.ppm
cargo run --locked --offline -- --round-trip new-frame-directory
```

The render command uses the window's framebuffer path at 1120×740. It walks to Sam's and draws a three-segment pencil mark near the bridge, then writes a P6 PPM. It requires no display. The round-trip command records seven frames from the same native renderer, from the dayroom to Sam's and home, then outside once more to inspect the retained map.

## What runs here

`data/1974.tsv` stores the seed-1974 geography in q/r order. Columns are q, r, terrain, elevation, road flag and printed label. It contains 61 hexes in a radius-four parish. Labels use short gazetteer forms. Numbers on the sheet refer to entries in the right-hand gazetteer. A printed line joins neighbouring road cells. The scout may travel to any adjacent in-bounds cell.

Immutable geography, observed hexes and sketch segments have separate types. The printed sheet is public cartography; teal ticks indicate the scout's observations. The sketch stores integer flat-world points. The loader validates both endpoints, caps input at 32 KiB and rejects more than 1,024 segments. A successful save replaces the old file via a same-directory rename. Each run models one local scout and has no session transport, other-seat view or capability to change a route. Future networked seat ownership must be enforced at the session boundary.

## Verification

The normal Rust tests exercise topology, projection/picking, zoom anchoring, bounded strokes, layer independence, travel and file round trips. Production leaf functions in `src/kernel.rs` carry Pearlite contracts for exact radius-four membership over signed inputs, zoom bounds/interior identity, and bounded sketch growth with valid endpoints. The sketch contract takes endpoint validation results as inputs; it does not prove floating-point picking, file parsing, ownership or rendering.

The standalone proof manifest points directly at that module. With the repository's Creusot 0.15.0 toolchain (nightly-2026-08-03) and Why3 provers, run from the repository root:

```sh
cd verification/parish
cargo creusot --only coma --span-mode relative
cargo creusot --only prove --no-cache
```

## Reproduce a process restart without a display

With Rust 1.89 or newer, build with `cargo build --release --locked`. In an empty scratch directory, use the same fresh, absolute XDG_STATE_HOME directory for both invocations. Run the binary with `--field-replay`; give each invocation its own input below. The replay uses the same load and normal-quit save as the desktop window.

First invocation:

```text
gate
gate
walk 1 0
mark -58 30 -48 16
mark -48 16 -41 22
mark -41 22 -31 9
frame at-sams.ppm
quit
```

Second invocation:

```text
frame resumed.ppm
walk 0 0
frame at-gate.ppm
gate
frame inside.ppm
bench
quit
```
