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

The cutaway route is Linux/X11 and uses Rust 1.99.1 in the documented setup.

## Elixir/OTP seats

```sh
cargo build --locked --offline
cd server
mix test --warnings-as-errors
iex -S mix
```

Elixir 1.18 / OTP 27 is the tested combination and there are no Hex
dependencies.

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
