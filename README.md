# Rattle from Zero: a ledger that never loses money

[![ci](https://github.com/oddlyyogi/rattle-from-zero/actions/workflows/ci.yml/badge.svg)](https://github.com/oddlyyogi/rattle-from-zero/actions/workflows/ci.yml)

The code for the **Rattle** video course. Rattle is Anthropic's research language (github.com/anthropics/rattle): Rust-like
code whose contracts are proved down to the machine code. One project, **ledger**, grows chapter by chapter: a small bank
ledger whose promises (README.md) become contracts and proofs.

**Rattle is a research preview**: not maintained, not security audited, with known holes, and x86-64 Linux only. Read its
threat model before trusting any result. Nothing here is meant for production.

The root of this repository is the latest chapter's project. Each chapter's finished project is in [`chapters/`](chapters).

| # | Chapter | Folder |
|---|---------|--------|
| 1 | Why Code Needs Proofs Now | [chapters/01-why-code-needs-proofs-now](chapters/01-why-code-needs-proofs-now) |
| 2 | Build the Rattle Compiler | [chapters/02-build-the-rattle-compiler](chapters/02-build-the-rattle-compiler) |
| 3 | Rust You Already Know | [chapters/03-rust-you-already-know](chapters/03-rust-you-already-know) |
| 4 | Promises Your Functions Keep | [chapters/04-promises-your-functions-keep](chapters/04-promises-your-functions-keep) |
| 5 | No More Out-of-Bounds Bugs | [chapters/05-no-more-out-of-bounds-bugs](chapters/05-no-more-out-of-bounds-bugs) |
| 6 | When the Prover Gets Stuck | [chapters/06-when-the-prover-gets-stuck](chapters/06-when-the-prover-gets-stuck) |
| 7 | Loops That Provably Finish | [chapters/07-loops-that-provably-finish](chapters/07-loops-that-provably-finish) |
| 8 | Bugs the Compiler Refuses | [chapters/08-bugs-the-compiler-refuses](chapters/08-bugs-the-compiler-refuses) |
| 9 | Proofs Down to Machine Code | [chapters/09-proofs-down-to-machine-code](chapters/09-proofs-down-to-machine-code) |
| 10 | Let Claude Write the Proofs | [chapters/10-let-claude-write-the-proofs](chapters/10-let-claude-write-the-proofs) |

## Build and prove

Rattle needs x86-64 Linux with AVX2 (16 GiB to use, 32 GiB and a few hours to build the compiler). Build the compiler at
commit `3237c1496bb7566637d2bacf51c67d8c984d4e56` as its README describes, then follow the chapter's own README.

CI (`.github/workflows/ci.yml`) runs `check.sh`: layout and leak checks only. It does not build Rattle, because
bootstrapping the compiler takes hours; the proofs are checked by the builds shown in the videos.

## Versions

Rattle at commit 3237c14 (2026-12-17), Bazel 9.3.1 (Bazelisk 1.31.0), Ubuntu 26.04 LTS.

## License

Apache License 2.0 (see LICENSE). Files under `notes/` quote Rattle's own sources (Copyright 2026 Anthropic PBC,
Apache-2.0) and say which file they come from.
