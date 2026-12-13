<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000006
parent: 019c0000-0000-7000-8000-000000000005
position: 50
kind: page
tags:
  - maintainers
  - security
archived: false
-->
# Security and releases

## Trust boundaries

- The live kitchen is loopback-only and opt-in. Its private link is a bearer
  secret: keep it private, do not paste it into logs or issues, and stop the
  process when finished. The secret is kept out of stdout; launchers receive
  it through a private file/FIFO route.
- The Gossamer hub embeds its HTML, accepts a single user-initiated launch
  action, and provides no local web server, game command string from the page,
  or shared Gossamer IPC channel for that launch.
- In the Elixir/OTP route, the trusted lobby hands each caller only their own
  handle. The session orders requests and Rust decides the rules. Seat handles
  are local OTP handles, not network credentials.
- A personal page/view is a release channel. Renderers and recordings must not
  expose another seat's private state merely because the underlying session
  knows it.
- Sektor 4 saves are browser-local JSON/localStorage data. Treat imported
  saves as untrusted input.

## What is not claimed

The OTP route is not persistence across a VM restart, network authentication,
a Bevy client, or a seven-day campaign. The cutaway's Bevy App/ECS use does
not make every SOP surface a Bevy client. Proof artefacts establish only the
claims and models named in `verification/`; they are not a blanket proof of
the whole game.

## Release discipline

Before a release or public playtest:

1. Run the relevant Rust, Bun and Elixir test routes from
   [Building and Testing](Developers--Building-and-Testing).
2. Check that private links/secrets do not appear in stdout, CI logs, issues
   or screenshots.
3. Verify save compatibility and state clearly which previews cannot read or
   change native saves.
4. Record toolchain versions and any pinned external checkout, especially
   Gossamer for the native hub/kitchen host.
5. Update this wiki when a planned feature becomes implemented—or when an
   implemented route is removed.

The repository's own
[release rule](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/blob/main/docs/release-rule.md)
and [private set](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/blob/main/docs/private-set.md)
are the detailed sources.
