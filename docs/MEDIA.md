# Media and reviewer notes

[![Qorx. Find the lines that matter. Watch the 33-second CLI demo.](assets/qorx-film.jpg)](https://bbrainfuckk.github.io/qorx/trailer.html?mix=4)

This page is for editors, reviewers, and maintainers who need a short factual
summary of Qorx.

## Find the lines that matter

A saved note disappears on reload. In 33 seconds, the film follows a local Qorx search from a question to four lines of JavaScript. A developer changes one storage key and reloads the page to check the fix. The animated interface illustrates a reproducible CLI result. The film includes English narration by the ElevenLabs voice Matilda, soft sustained chords and synchronized captions.

[Watch with captions and transcript](https://bbrainfuckk.github.io/qorx/trailer.html?mix=4) · [Download the 4K film at 60 fps](https://bbrainfuckk.github.io/qorx/assets/qorx-find-the-lines.mp4?v=4) · [Cover](assets/qorx-film.jpg) · [Source example](https://github.com/bbrainfuckk/qorx/tree/main/examples/notes)

The [earlier three-minute film](https://youtu.be/FZGEr7GXuTI) introduces Qorx Void for Windows. The [earlier cover](assets/qorx-img.jpg) combines the Qorx identity with Jan Matejko’s 1873 painting [*Astronomer Copernicus, or Conversations with God*](https://commons.wikimedia.org/wiki/File:Jan_Matejko-Astronomer_Copernicus-Conversation_with_God.jpg).

## Summary

Qorx 1.0.9 is a provider-agnostic programming language, compiler, portable bytecode
runtime, and local context resolver. It defines `.qorx` source, compiled
`.qorxb` bytecode, and `qorx://` handles.

Qorx is not a hosted AI service. It is not a general compression system. It
works when a workflow carries Qorx source, bytecode, evidence packs, or handles
and has a resolver available.

## Basic facts

| Field | Value |
| --- | --- |
| Project | Qorx |
| Creator | Marvin Sarreal Villanueva |
| Location | Metro Manila |
| Current public version | 1.0.9 |
| Initial public release line | May 1, 2026 |
| Compiler bootstrap | Rust |
| Self-hosted status | Not yet proven; see `SELF_HOSTING.md` |
| Source extension | `.qorx` |
| Bytecode extension | `.qorxb` |
| Handle scheme | `qorx://` |
| License | AGPL-3.0-only |
| Repository | https://github.com/bbrainfuckk/qorx |
| Handbook | https://bbrainfuckk.github.io/qorx/ |
| Banner image | https://raw.githubusercontent.com/bbrainfuckk/qorx/main/docs/assets/qorx-film.jpg |

## Install surfaces

The [1.0.9 release](https://github.com/bbrainfuckk/qorx/releases/tag/v1.0.9) includes Windows, macOS and Linux builds for x64 and ARM64, with SHA-256 checksums. Registry versions can differ.

- Source: https://github.com/bbrainfuckk/qorx
- Crates.io package page: https://crates.io/crates/qorx
- npm package page: https://www.npmjs.com/package/@brainfukk/qorx
- PyPI package page: https://pypi.org/project/qorx/
- AUR package page: https://aur.archlinux.org/packages/qorx
- Homebrew tap: https://github.com/bbrainfuckk/homebrew-qorx
- Scoop bucket: https://github.com/bbrainfuckk/scoop-qorx
- Independent review brief: https://bbrainfuckk.github.io/qorx/INDEPENDENT_REVIEW.html

## Technical review questions

These are fair questions to test against the implementation:

- Is `.qorx` better described as a small language or as a configuration format?
- Is the `.qorxb` bytecode layer useful outside the CLI?
- Does resolving local handles reduce repeated prompt payloads in real workflows?
- What data should be allowed into local evidence packs?
- What are the operational boundaries for resolver trust, receipts, and cache?

## Boundaries

Qorx can resolve Qorx-known local handles, bytecode, indexed evidence, cache
entries, and receipts. It cannot reconstruct arbitrary unknown files from a tiny
message. It cannot make a remote model know hidden local data without a resolver
path. Its token accounting is deterministic local estimation unless another
tokenizer is explicitly named.

## Contact

Marvin Sarreal Villanueva

- marvin@idra-ai.com
- msarvillan@gmail.com
