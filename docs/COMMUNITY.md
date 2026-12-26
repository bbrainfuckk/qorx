# Qorx public source

This repository is the canonical public source for Qorx.

The public source lets people inspect the implementation, build the CLI, test
the language/runtime model, verify the research claims, and use Qorx in local
evidence-first workflows. It is the public source line, not a dead sample.

## Included

- AGPL source code.
- `.qorx` source parsing.
- `.qorxb` bytecode.
- local indexing and search.
- strict evidence answers.
- B2C accounting estimates.
- SAFE-R claim checks.
- source build instructions.
- release-asset recipes for maintainer tags.
- package-channel files for PyPI, npm, Arch/AUR, Homebrew, Scoop, WinGet, Snap,
  Docker, Nix, and Deb/RPM packaging through nfpm.
- live public metrics through the Qorx Community Metrics worker.

## Qorx Void

[Qorx Void](https://qorx.idra-ai.com/) is the paid app for Windows and Linux. The
first 24 hours are free and need no card. After that it is $5 a month, $30 a year
or $50 once, plus tax. Get it from the
[Microsoft Store](https://apps.microsoft.com/detail/9NDC66CH9VL8?mode=direct) or
[for Linux](https://qorx.idra-ai.com/downloads#linux).

Void works in several projects at once, finds more in the search test, lets your
assistant save and find notes for each project, and shows today's savings in an
app window. The README has [the full list](../README.md#qorx-void).

Package-channel files in this repo install or build Qorx. They do
not add Void account services, and they do not cap local CLI usage. Release assets
are live only after a maintainer attaches them to a GitHub release.

Local source-built commands such as `index`, `pack`, `squeeze`,
`strict-answer`, `qorx-check`, `qorx-compile` and `skills share` stay local and
free in this repository. Access to the app is checked by the Qorx account
service, not inside the AGPL source binary. That keeps the source honest:
people can study and fork the local code, but the official app still needs a
valid account.

## What the community build runs

The source runs every command it contains, including `daemon`, `tray`,
`integrate` and `skills`. The paid app, with its signed builds, account access and
updates, lives outside this repository.

## Forks

The AGPL license allows forks under its terms. The Qorx name, logo, official
release identity, and product marks are not granted for confusing use. A fork
must not imply that it is the official Qorx distribution.

Qorx can be built for source review, experimentation, and local use.
