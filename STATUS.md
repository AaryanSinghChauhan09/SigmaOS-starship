# STATUS — SigmaOS-SigmaOS-starship

## State

Implemented. Rust crate `sigmaos-starship` (lib `sigmaos_starship_lib`)
+ `sigmaos-starship` CLI binary.

## What works

- Module rendering: username, hostname (ssh_only), directory
  (home-collapse, `truncation_length`), git_branch, git_status
  (dirty/ahead/behind/diverged via `.git` files), cmd_duration,
  line_break, character (success/error/vim modes).
- Format-string engine: `$module`, `$all`, `[literal](style)` with
  nested `$var` interpolation, `$$` escape, word-boundary matching.
- Style parser → SGR: `fg:`/`bg:` hex + named colors, bold/dimmed/
  italic/underline/strikethrough/reverse.
- TOML config (`toml` crate) with `[module]` tables, `disabled`,
  `style`, `format`, `options`; `--config`, `--print-config`,
  `SIGMAOS_STARSHIP_CONFIG`, `~/.config/starship.toml` discovery.
- Context inputs: `PWD`/`--path`, `USER`/`LOGNAME`, uid 0 check,
  `SSH_CONNECTION`, `STARSHIP_SHELL`-style env hooks
  (`CMD_DURATION_MS`, `LAST_EXIT_CODE`, `VI_CMD_MODE`).
- Exit codes: 0 success, 1 render/IO error, 2 usage error.

## Tests

- 13 lib unit tests + 6 CLI integration tests (AAA).
- `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt` clean.

## Known limits

- No `starship init` shell-integration snippets (renderer only).
- Git status reads `.git` files directly; no `git` subprocess fallback,
  no worktree/`gitdir:` indirection beyond the common `.git` file form.
- Module set is fixed; unknown `$name`s in foreign configs render empty
  (documented degradation, not an error).
- Style strings support the documented subset; unsupported style keys
  are ignored rather than rejected.
- Nerd-font glyphs appear only when the configured symbols request
  them; default symbols are ASCII/Unicode-safe.

## Next

- Publish to GitHub (rate-limit pending at time of writing).
- Optional: `init` subcommand emitting shell rc snippets per shell.
