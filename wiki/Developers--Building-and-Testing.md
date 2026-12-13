<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000009
parent: 019c0000-0000-7000-8000-000000000007
position: 80
kind: page
tags:
  - developers
  - testing
archived: false
-->
# Building and testing

Run commands from the repository root unless stated otherwise.

## Rust ward

```sh
cargo test --locked --offline
cargo build --locked --offline
cargo run --locked --offline
```

## First shift and cutaway

```sh
cargo run --locked --manifest-path crates/sop-parish/Cargo.toml -- --first-shift
cargo fetch --locked --manifest-path crates/sop-cutaway/Cargo.toml
tools/run-ward-cutaway.sh
cargo test --locked --offline --manifest-path crates/sop-cutaway/Cargo.toml
```

The first-shift crate declares Rust 1.89+. The cutaway route is Linux/X11 and uses Rust 1.99.1 in the documented setup; its manifest does not itself declare a `rust-version`.

## Elixir/OTP seats

```sh
cargo build --locked --offline
cd server
mix test --warnings-as-errors
iex -S mix
```

`server/mix.exs` declares Elixir `~> 1.16` and no Hex dependencies. CI tests Elixir 1.18.6 / OTP 27.3.4.21.

## Verification: Creusot and other provers

The ward workflow runs the Creusot executable control, and the Creusot-image
workflow runs the full route in the pinned prover image:

```sh
verification/creusot/check.sh --test-only
verification/creusot/check.sh
```

The full route requires `cargo-creusot` 0.15.0 with its matching nightly and
provers, as installed by `.github/workflows/ward.yml`; it is not part of an
ordinary Rust build. Idris 2, Agda, Rocq and Lean checks also live under
`verification/` and the ward workflow. There is no Haskell or ReScript in
this repository, and the JavaScript runtime is Bun, not Deno.

## Sektor 4 and JavaScript tools

Use Bun 1.3.14, not `npm` or `npx`:

```sh
bun install --frozen-lockfile --ignore-scripts
bun run test
bun run serve
```

`bun run test` runs the Sektor 4 smoke/DOM checks and the iso, ward,
recording, hub and launcher tests named in `package.json`.

## Gossamer hub

The native hub additionally needs Zig 0.15.2, pkg-config, GTK 3 and
WebKitGTK 4.1 development packages, plus the pinned Gossamer checkout named in
the README. Rebuild the host after editing its embedded HTML; rebuilding it is
not required for ordinary Rust-game iteration.

## Wiki

Edit pages in `wiki/`, keep BerryWiki metadata ids unique, set each non-root
page's parent, and update `_Sidebar.md`. Run `berrywiki check wiki` locally;
the proposed CI workflow is recorded in [Contributing](Developers--Contributing)
and needs a maintainer with workflow permission to land it. The Markdown
remains usable without BerryWiki.
