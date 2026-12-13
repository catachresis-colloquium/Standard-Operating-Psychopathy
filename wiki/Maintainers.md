<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000005
parent: 019c0000-0000-7000-8000-000000000001
position: 40
kind: page
tags:
  - maintainers
archived: false
-->
# Platform maintainers

This section is for people keeping SOP buildable, testable and safe to run.
See [Security and Releases](Maintainers--Security-and-Releases) for trust
boundaries and release discipline.

## Supported routes and toolchains

| Route | Current requirement |
| --- | --- |
| Ward terminal/session | Rust 1.85+; offline build after installation |
| First household shift | Rust; native Linux/X11 playtest |
| Cutaway | Rust 1.99.1, Linux/X11, standalone display dependencies |
| Gossamer hub/kitchen host | Linux/X11, Zig 0.15.2, pkg-config, GTK 3, WebKitGTK 4.1, pinned Gossamer checkout |
| Sektor 4 and JS tests | Bun 1.3.14; do not substitute `npm`/`npx` |
| Two local seats | Elixir 1.18 / OTP 27 tested; no Hex dependencies |

The JavaScript runtime is still needed for Sektor 4, kitchen assets and tests
even though the ward rules are Rust. Removing it would require replacing those
surfaces, not merely renaming package-manager commands.

## CI shape

The repository has GitHub workflows for general tests, St Gabriel's ward
checks, and the Creusot image. Ward jobs carry explicit `timeout-minutes`
values appropriate to their work, including longer limits for proof jobs.
A BerryWiki structure check over `wiki/` should be added by a maintainer with
workflow permission; the proposed workflow is recorded in
[Contributing](Developers--Contributing). It validates page metadata, parents,
duplicate ids and links without making the pages depend on BerryWiki at read
time. Until that workflow lands, do not claim the check is running in CI.

Do not enable additional quality scanners merely because a settings page
offers them. Check overlap with CodeQL/Hypatia, supported languages, Actions
minutes and billing first; Rust coverage matters more here than another
JavaScript-only report.
