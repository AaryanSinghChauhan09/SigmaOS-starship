---
name: sigmaos-starship-maintenance
description: Maintain SigmaOS-starship (system): Configurable shell-prompt renderer: module system, starship-compatible format strings, git branch/status, ANSI styling
---

# SigmaOS-starship Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-starship` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-starship` · **Version:** `0.1.0` · **Category:** `system` · **Maturity:** `Beta`
- **Primary Language:** `Rust` · **Source Files:** 2 (868 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `sigmaos-starship`, `shell-prompt-renderer`
- **Depends On:** None declared
- **Test Evidence:** 19 tests green; clippy -D warnings clean; live-verified against foreign starship.toml
- **Next Milestone:** Published; ongoing maintenance

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `wiki/Development-Plan.md`: per-component phased roadmap and open-source OS parity targets.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`, `src/main.rs`

## 3. Domain Rules & Open-Source OS Parity (CLI Utilities, Coreutils, Developer Tools & Libraries)

- **Competitor Parity Benchmarks (Internal Reference Only):** GNU/BSD coreutils, GNU Coding Standards (gcc/binutils/make/gettext/diffutils/findutils/gawk/sed/grep/tar/autotools/bison/flex/m4), LLVM/Clang, Meson/Ninja/pkgconf, zlib/zstd/lz4/bzip2/pcre2/file, ripgrep/fd, git/Jujutsu, POSIX/SUSv4.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Follow GNU/POSIX CLI conventions: `-h`/`--help` and `-V`/`--version` print to stdout and exit 0, `--` ends options, `-` reads stdin, and usage errors exit 2 on stderr.
  - Provide fast startup, deterministic exit codes, clean stdin/stdout/stderr separation, `SIGPIPE`/locale awareness, and `--json` output where applicable.
  - Stream large inputs incrementally without unbounded memory allocation.
  - Keep library logic (`src/lib.rs`) decoupled from CLI argument parsing (`src/main.rs`).
  - Test valid flags, invalid arguments, stdin/stdout pipes, and non-zero failure paths using AAA + FIRST.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Ensure `tests/` CLI integration tests cover `--help`, invalid flags, and edge cases.
- [ ] Keep `README.md`, `STATUS.md`, and `wiki/` aligned with implemented flags only.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
