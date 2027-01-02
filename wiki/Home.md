# SigmaOS-starship

Configurable shell-prompt renderer: module system, starship-compatible format strings, git branch/status, ANSI styling

**Status:** Beta · stability `beta` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-starship`, `shell-prompt-renderer`
- **Depends on:** none declared
- **Test evidence:** `19 tests green; clippy -D warnings clean; live-verified against foreign starship.toml`
- **Next milestone:** Published; ongoing maintenance

## Overview

A configurable shell-prompt renderer for SigmaOS — a self-contained,
dependency-light implementation inspired by the starship prompt.

## Features

- **Module system**: `username`, `hostname`, `directory`, `git_branch`,
  `git_status`, `cmd_duration`, `line_break`, `character` — each
  individually stylable and disable-able.
- **Starship-compatible format strings**: `$module`, `$all`,
  `[literal](style)` segments (with `$variable` interpolation inside
  literals), and `$$` escaping. Foreign starship configs degrade
  gracefully — unknown modules render empty rather than as literal
  noise.
- **Style language**: `fg:#hex`/`bg:#hex`, named ANSI colors, `bold`,
  `dimmed`, `italic`, `underline`, `strikethrough`, `reverse` —
  emitted as SGR sequences.
- **Git integration**: branch name, dirty/ahead/behind/diverged state,
  and per-state symbols, all read from `.git` plumbing files without
  shelling out.
- **Environment hooks**: `CMD_DURATION_MS`, `LAST_EXIT_CODE`,
  `VI_CMD_MODE` drive the duration, exit-code, and vim-mode modules.

## Configuration

TOML config at `~/.config/starship.toml` (override with
`--config PATH` or `SIGMAOS_STARSHIP_CONFIG`):

```toml
format = "$all$character"

[directory]
truncation_length = 3
style = "bold cyan"

[git_branch]
symbol = ""
style = "bold purple"

[character]
symbol = "❯"
vicmd_symbol = "❮"
style = "bold green"   # red automatically when LAST_EXIT_CODE != 0
```

`--print-config` dumps the effective default configuration.
`--path DIR` renders against an arbitrary directory (useful for tests
and shell integration).

## Usage

```sh
sigmaos-starship                 # print prompt for $PWD
sigmaos-starship -p /some/dir    # render against another path
sigmaos-starship --config cfg.toml
sigmaos-starship --print-config
```

Shell integration: `PS1="$(sigmaos-starship)"` or
`eval "$(sigmaos-starship init zsh)"`-style wrappers are left to the
user's rc — the tool is a pure renderer.

## Development

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later. See `LICENSE`.

## See Also

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-starship)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
