<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000001
parent: null
position: 0
kind: page
tags:
  - index
  - sop
archived: false
-->
# Standard Operating Psychopathy wiki

**Standard Operating Psychopathy (SOP)** is a game project built around
St Gabriel's, Ward 4, private knowledge, and what one seat may observe of a
shared world. It also contains **Sektor 4**, a separate German-language
browser bunker-management prototype.

This wiki is maintained in [BerryWiki](https://github.com/metadatastician/berrywiki)
format in the repository's `wiki/` directory. The pages are ordinary Markdown:
they remain readable and editable without BerryWiki and can be mirrored to the
GitHub Wiki. Repository source and design documents remain authoritative where
this wiki summarises them.

## About

**The First Week at St Gabriel's** is the current playable prototype slice of a larger game, not the whole of SOP: Ward 4, the tea trolley that has not come, and what Margaret, Dennis and the other residents privately know, remember and can do. The wider design reaches beyond Ward 4 to the other wards, records and identities, Saint Leonard's NoBlock, and survival after institutional failure; those parts are design direction, not all implemented. A player-facing SOPopedia for world lore is planned separately from this four-audience technical wiki. Playable routes include the Rust *No tea left* rehearsal, the native first household shift, an optional Linux/X11 cutaway and a loopback live-kitchen rehearsal, with local Elixir/OTP two-seat ordering. **Sektor 4** remains a separate German-language browser bunker prototype in the same repository; it is not the whole game, and SOP is no longer described by the older browser/CRT-terminal framing.

## Choose your audience

| Audience | Start here | What it covers |
| --- | --- | --- |
| Players and other users | [Users](Users) | What exists, how to start it, controls, saves and limits |
| Platform maintainers | [Platform Maintainers](Maintainers) | Toolchains, CI, security boundaries, releases and operations |
| Developers | [Developers](Developers) | Architecture, build/test routes and contribution practice |
| Theorists | [Theorists](Theorists) | Observation, privacy, information flow and verification claims |

## Current shape, honestly

- **Playable now:** the Rust *No tea left* terminal rehearsal, the native
  first household shift, an optional Linux/X11 cutaway, a loopback live-kitchen
  rehearsal, and the Sektor 4 browser prototype.
- **Implemented locally:** an Elixir/OTP two-seat session that orders requests
  while Rust decides the rules. It is not network authentication, persistence
  across a VM restart, or a seven-day campaign.
- **Bevy:** the cutaway uses Bevy App/ECS with a software framebuffer on X11.
  That is not yet a general Bevy client for the whole game.
- **Planned or open:** private recovery/admission for separate clients, a
  tested one-seat graphical client, durable recovery, and the full playable
  week described in the repository's ultraplan.

SOP is a joint work by Joshua Jewell (taking the lead) and Jonathan Jewell (in reserve). Code is MPL-2.0; documents are CC-BY-SA-4.0. See the repository `LICENSE`.

The name **Sektor 4** is legacy terminology for the separate bunker prototype and is to be retired in favour of the Ward 4 / mental-health survivorship framing; the code, paths and saves have not yet been renamed, so this wiki still names the prototype where that is the accurate current identifier.

See [Glossary](Glossary) for project terms and the
[repository README](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy)
for the canonical launch instructions.
