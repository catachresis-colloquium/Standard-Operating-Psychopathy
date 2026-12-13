<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000008
parent: 019c0000-0000-7000-8000-000000000007
position: 70
kind: page
tags:
  - developers
  - architecture
archived: false
-->
# Architecture

| Area | Location | Role |
| --- | --- | --- |
| Ward rules | `crates/sop-ward/` | Rust kernel, views, worker, console/demo/live-kitchen routes |
| Parish/first shift | `crates/sop-parish/` | Native first household shift, residents, replay and rendering |
| Cutaway | `crates/sop-cutaway/` | Linux/X11 side-on rehearsal; Bevy App/ECS plus software framebuffer |
| Session | `server/` | Elixir/OTP ordering and seat handles; Rust worker decides rules |
| Sektor 4 | `sektor4/` | Separate browser bunker prototype |
| Tools/previews | `tools/` | Serve script, recordings, iso/ward previews, Gossamer/Zig hosts, tests |
| Verification | `verification/` | Session contract, proof map, Creusot route, Idris 2/Agda/Rocq/Lean artefacts, pantry/enaction/mathesis checks |
| Design record | `docs/` | Ultraplan, design journal, rendering, theory, release rule and audits |

## Data and authority flow

For two local seats, the trusted Elixir lobby gives each caller only their
handle. `Ward.view/1` returns a fresh personal page rather than the log. The
session orders requests; the Rust worker applies the rules. A dead Rust worker
can be rebuilt from the live session's private journal, but that is not
persistence across a VM restart.

Renderers are not neutral windows into total state. A page, recording or
graphical view is a release of information to a particular seat and must be
designed as such.

## Explicit non-goals in the current code

No network authentication or public multiplayer service is claimed. Bevy is
used in the cutaway, not as a universal client. The Gossamer hub previews do
not read or mutate native saves. Sektor 4 does not share ward state. Its name is legacy terminology slated for retirement; renaming the prototype, its paths and its saves is a separate migration that has not happened yet.
