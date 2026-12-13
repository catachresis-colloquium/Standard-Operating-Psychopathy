<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000003
parent: 019c0000-0000-7000-8000-000000000002
position: 20
kind: page
tags:
  - users
  - getting-started
archived: false
-->
# Getting started

## No tea left (terminal)

From a repository checkout, with Rust 1.85 or newer:

```sh
cargo run --locked --offline
```

At the `>` prompt, enter `m` for Margaret's page or `d` for Dennis's. Actions
are entered as the resident's letter followed by an action, for example
`m walk` and `m tin`. Enter `quit` to leave.

Useful scripted variants:

```sh
cargo run --locked --offline -- --demo
cargo run --locked --offline -- --demo --len-checks
cargo run --locked --offline -- --demo --drawer
```

## First household shift

This crate requires Rust 1.89 or newer.

```sh
cargo run --locked --manifest-path crates/sop-parish/Cargo.toml -- --first-shift
```

The native playtest starts in the dayroom. Escape saves and exits. While the
scout is outside, F2/F3 follow Dennis or Margaret, W walks across the ward,
and F1 returns to the scout. See the
[parish README](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/blob/main/crates/sop-parish/README.md)
for the full controls and handover.

On Linux/X11, `./sop-playtest` or `./sop --playtest` skips the hub and starts
the current Rust First Shift after building. `./sop` opens the offline Gossamer
hub; its character, inventory and visitor screens are previews and cannot read
or change a native save.

## Live kitchen

```sh
cargo run --locked --offline -- --live-kitchen
```

Open the private link shown on the terminal in a browser on the same machine
and keep that link private. The bearer secret is deliberately kept out of
stdout so redirected logs do not capture it. Stop with Ctrl+C. This is an
opt-in loopback-only rehearsal, not a LAN game, recording, second player, or
change to the OTP v1 port.

## Side-on cutaway

With Rust 1.99.1 and Linux/X11:

```sh
cargo fetch --locked --manifest-path crates/sop-cutaway/Cargo.toml
tools/run-ward-cutaway.sh
```

Press W to walk, S to search the biscuit tin when offered, and T to take the
key after finding it. E takes Dennis through the entrance onto the grounds;
arrow keys move there and P switches between plan and isometric views.
Return to the ochre entrance and press E to re-enter. Escape closes the
window and Rust session.
