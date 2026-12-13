# Security policy

Standard Operating Psychopathy treats save files, imported recordings and
other player-supplied data as untrusted input.

## Reporting

Please report suspected vulnerabilities privately to the repository
maintainers through GitHub's private vulnerability reporting for this
repository if it is enabled. Do not publish exploit details, secrets or
player data in a public issue or pull request.

Include, where possible:

- the affected commit, file and entry point;
- a minimal reproduction using fictional data;
- the observed impact and any bounds already in place;
- whether the issue affects local play only or a hosted/multiplayer route.

## Handling rules

- Never commit secrets, private keys, tokens or real player data.
- Validate size before parsing untrusted files; validate structure before
  committing loaded state.
- Escape untrusted strings before placing them in HTML, and allowlist CSS
  classes, device kinds, resource keys and other enumerated values.
- Do not weaken a failing security test to make it pass; fix the exposed
  behaviour or document why the test itself is wrong.
- Workflow, ruleset and branch-protection changes need maintainer review.
