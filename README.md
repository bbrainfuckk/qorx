<p align="center"><picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/readme/hero-phone-dark.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/hero-phone.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/hero-dark.svg"><img src="docs/assets/readme/hero.svg" width="100%" alt="Qorx. A stack of files. One useful line. Free and open source, with Rust inside."></picture></p>

<p align="center"><a href="https://github.com/bbrainfuckk/qorx/releases/latest"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/get-dark.svg"><img src="docs/assets/readme/get.svg" height="46" alt="Download free"></picture></a> <a href="https://bbrainfuckk.github.io/qorx/trailer.html?mix=4"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/film-dark.svg"><img src="docs/assets/readme/film.svg" height="46" alt="Watch the 33-second film"></picture></a> <a href="https://qorx.idra-ai.com/"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/void-dark.svg"><img src="docs/assets/readme/void.svg" height="46" alt="Get the app, $5 a month"></picture></a></p>

# Qorx

Qorx helps your coding assistant find the lines that explain a bug. It indexes your project on your computer and returns short excerpts with file names and line numbers you can check. [Read the handbook](docs/index.md)

<p align="center"><picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/readme/ticker-phone-dark.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/ticker-phone.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/ticker-dark.svg"><img src="docs/assets/readme/ticker.svg" width="100%" alt="Free and open source. Rust inside. Windows, macOS and Linux. Your index stays on your PC. No account. No API key. Cites file and line."></picture></p>

<p align="center"><picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/readme/works-with-phone-dark.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/works-with-phone.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/works-with-dark.svg"><img src="docs/assets/readme/works-with.svg" width="100%" alt="Works with Claude Code, Codex, OpenCode and Antigravity"></picture></p>

> i kept hitting my limit on Claude Code and Codex. i'd paste one error and it would read the whole file again, when the answer was 3 lines.
>
> **Marvin Sarreal Villanueva**, creator of Qorx

## Install

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/h-install-dark.svg"><img src="docs/assets/readme/h-install.svg" height="58" alt=""></picture></p>

Get **[Qorx CLI 1.0.9](https://github.com/bbrainfuckk/qorx/releases/tag/v1.0.9)** for Windows, macOS or Linux. Pick the archive for your processor, check its `.sha256` file, extract it and put the folder containing `qorx` on your `PATH`.

On Windows with [Scoop](https://scoop.sh), run

```powershell
scoop bucket add qorx https://github.com/bbrainfuckk/scoop-qorx
scoop install qorx/qorx
qorx --version
```

<details>
<summary>Build from the release tag with Rust</summary>

```sh
cargo install --git https://github.com/bbrainfuckk/qorx --tag v1.0.9 --locked qorx
qorx --version
```

</details>

[All installation options](docs/INSTALL.md) · [What changed in 1.0.9](docs/releases/v1.0.9.md)

## Why does my note vanish on reload?

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/h-note-dark.svg"><img src="docs/assets/readme/h-note.svg" height="58" alt=""></picture></p>

The [two-file example](examples/notes) from the film saves “Call Sam at 4” and shows an empty note when you reload. Ask Qorx where the note is saved and loaded, and it returns four lines.

<p align="center"><picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/readme/excerpt-phone-dark.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/excerpt-phone.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/excerpt-dark.svg"><img src="docs/assets/readme/excerpt.svg" width="100%" alt="The whole project is about 432 tokens. Qorx returns lines 1, 2, 5 and 6 of notes.js, about 79 tokens."></picture></p>

[Line 2](examples/notes/notes.js#L2) saves the text under `"note"`. [Line 6](examples/notes/notes.js#L6) looks for `"draft"`. Qorx gives you the evidence. You or your assistant can make the fix.

```diff
-  return localStorage.getItem("draft") ?? "";
+  return localStorage.getItem("note") ?? "";
```

<details>
<summary><b>Try it yourself.</b> No account, model or API key is required.</summary>

From a scratch folder, clone this repository and enter it.

```sh
git clone --depth 1 https://github.com/bbrainfuckk/qorx.git
cd qorx
```

Use a fresh terminal and keep the example index separate from your usual project. Choose the command for your shell.

| Shell | Temporary index folder |
| --- | --- |
| PowerShell | `$env:QORX_HOME = Join-Path $env:TEMP ([guid]::NewGuid().ToString())` |
| macOS or Linux | `export QORX_HOME="$(mktemp -d)"` |

In that same terminal, run

```sh
qorx index examples/notes
qorx squeeze "saveNote loadNote localStorage" -l 1 -b 120
```

The first command maps the two files. The second asks for one matching excerpt with a budget of about 120 tokens. Look for these fields in the JSON output.

| Field | Result on the example |
| --- | --- |
| `evidence[0].path` | [`notes.js`](examples/notes/notes.js) |
| `evidence[0].line_numbers` | `[1, 2, 5, 6]` |
| `provider_calls` | `0` |

In a Windows x64 run with CLI 1.0.8, Qorx estimated **432 tokens indexed** and **79 tokens returned** including context formatting. These figures describe this example only. A model provider may count and bill tokens differently.

To check the change, run `python -m http.server 8080 --bind 127.0.0.1 --directory examples/notes` and open [the example](http://127.0.0.1:8080/) in a private window. Save a sample note, reload, edit line 6 and reload again. The original note should reappear. Press Ctrl+C to stop the server and close the demo terminal.

</details>

[Try 50 more questions with source citations](docs/FIELD_GUIDE.md)

## Connect it to your AI

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/h-connect-dark.svg"><img src="docs/assets/readme/h-connect.svg" height="58" alt=""></picture></p>

In a new terminal, open your own project folder and run `qorx index .`. Pick **one** command for your assistant. It updates that tool’s local configuration.

| Assistant | Command |
| --- | --- |
| Claude Code | `qorx install -p claude` |
| Codex | `qorx install -p codex` |
| OpenCode | `qorx install -p opencode` |
| Antigravity (beta) | `qorx install -p antigravity` |

Restart the assistant and try *“Use Qorx to find where this app saves my changes. Show me the file and line numbers before editing anything.”*

**What leaves your computer?** Indexing and `squeeze` run locally. A connected assistant may send the excerpts it receives to its model provider. [Read the privacy and security boundaries](docs/security-and-boundaries.md).

## Qorx Void

<p align="center"><a href="https://qorx.idra-ai.com/"><picture><source media="(max-width: 600px) and (prefers-color-scheme: dark)" srcset="docs/assets/readme/app-phone-dark.svg"><source media="(max-width: 600px)" srcset="docs/assets/readme/app-phone.svg"><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/app-dark.svg"><img src="docs/assets/readme/app.svg" width="100%" alt="More than one project? Qorx Void. Only $5 a month on Windows and Linux. 24 hours free, no card."></picture></a></p>

The Qorx in this repository is free and works on its own, without an account. [Qorx Void](https://qorx.idra-ai.com/) is the paid app, and it does more:

| | Free, this repository | Qorx Void, $5 a month |
| --- | --- | --- |
| Projects | One at a time | Up to 12 it finds by itself, plus any you add |
| Search test | 5 of 31 answers found | 17 of 31 answers found |
| Your assistant can | Search and cite lines | Also find who calls a function, read just one function, and keep its own notes |
| Notes | One list for every project | Kept per project |
| App window | No. A tray icon on Windows and a page in your browser | Yes, with today’s savings |
| Runs on | Windows, macOS and Linux | Windows and Linux |

Search test: 31 questions about Qorx’s own code, asked with `qorx squeeze` on the same files, with at most 900 tokens per answer. It’s a small test, so your project can differ.

Try Void free for 24 hours, no card needed.

[Get it for Windows](https://apps.microsoft.com/detail/9NDC66CH9VL8?mode=direct&cid=qorx_github_readme) · [Get it for Linux](https://qorx.idra-ai.com/downloads#linux) · [What’s open source](docs/VOID_BOUNDARY.md)

## Papers and hackathons

<p><picture><source media="(prefers-color-scheme: dark)" srcset="docs/assets/readme/h-papers-dark.svg"><img src="docs/assets/readme/h-papers.svg" height="58" alt=""></picture></p>

Three preprints by Marvin Sarreal Villanueva. None has been peer reviewed.

| Paper | What it covers |
| --- | --- |
| [Measuring Compact Local Evidence Carriers](https://doi.org/10.5281/zenodo.21739113) | How much text reaches the model? An audit of three Qorx runs. August 2026. |
| [Qorx Local Context Resolution](https://doi.org/10.5281/zenodo.19953308) | How an agent can point to a file without sending the whole thing. May 2026. |
| [Qvark](https://doi.org/10.6084/m9.figshare.32124841) | An earlier write-up: a local context gateway for large coding projects. April 2026. |

Qorx Zero is a small separate version, built for four hackathons in July 2026.

| Hackathon | Entry |
| --- | --- |
| AMD Developer Hackathon: ACT II | A question-routing agent. 78.9% accuracy in AMD’s scoring. |
| OpenAI Build Week | [Code](https://github.com/bbrainfuckk/qorx-zero-build-week) · [Demo](https://qorx-zero-build-week.omniscius.workers.dev) · [Film](https://youtu.be/GBPWgpuye-Q) |
| Qwen Cloud Global AI Hackathon | [Code](https://github.com/bbrainfuckk/qorx-zero-qwen-memory) |
| NamasteDev Hackathon | [Code](https://github.com/bbrainfuckk/qorx-zero-namaste) · [Demo](https://bbrainfuckk.github.io/qorx-zero-namaste/) · [Film](https://youtu.be/NjWIGFTAFok) |

## Under the hood

Qorx also includes a provider-agnostic programming language, a compiler and a local runtime. A `.qorx` file describes what to retrieve and how much context to return. The compiler turns it into `.qorxb` bytecode. [Start with the language guide](docs/handbook/language.md).

The name comes from *quark*. The idea behind the Void is to strip away repetition while keeping enough of the original source for someone else to check the answer. [Read the design background](docs/technology.md).

| Explore | Resources |
| --- | --- |
| Commands and integration | [CLI guide](docs/COMMANDS.md) · [Manual](docs/MANUAL.md) · [MCP implementation](src/mcp.rs) |
| Measurements | [Benchmarks and limits](docs/void/benchmarks.md) · [Token estimates](docs/METRICS.md) · [Technical credibility](docs/TECHNICAL_CREDIBILITY.md) |
| Research | [Qorx Local Context Resolution paper](https://doi.org/10.5281/zenodo.19953308) · [Research map](docs/research.md) · [References](docs/REFERENCE_PAPERS.md) |
| Project history | [Earlier cover, field results and acknowledgements](https://github.com/bbrainfuckk/qorx/blob/8c5fb1d1194b81b063960bc0de06e4c5cdc15f1e/README.md) · [Media kit](docs/MEDIA.md) |

## Build and verify

```sh
cargo fmt --check
cargo test --locked
cargo clippy --all-targets -- -D warnings
cargo build --release --locked
```

[Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Governance](GOVERNANCE.md) · [Cite Qorx](CITATION.cff) · [Trademarks](TRADEMARKS.md)

Created and maintained by **Marvin Sarreal Villanueva**. Code and operational documentation © 2026 Marvin Sarreal Villanueva, licensed under [AGPL-3.0-only](LICENSE).

[![Software DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.19875352.svg)](https://doi.org/10.5281/zenodo.19875352)
[![Preprint DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.19953308.svg)](https://doi.org/10.5281/zenodo.19953308)
[![Software Heritage](https://img.shields.io/badge/Software%20Heritage-archived-585550)](https://archive.softwareheritage.org/browse/origin/directory/?origin_url=https://github.com/bbrainfuckk/qorx)
[![Glama MCP server](https://glama.ai/mcp/servers/bbrainfuckk/qorx/badges/score.svg)](https://glama.ai/mcp/servers/bbrainfuckk/qorx)
