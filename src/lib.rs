//! starship — shell prompt engine for SigmaOS.
//!
//! Renders a configurable multi-module prompt: directory, git branch
//! (+ optional status via git delegate), username, hostname,
//! command duration, line break, and the final character. Config is
//! TOML in starship-compatible shape (`format`, per-module `format`,
//! `disabled`, `style`).
//!
//! Inspired by starship.rs; clean-room Rust.

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Engine errors.
#[derive(Debug, thiserror::Error)]
pub enum PromptError {
    /// Config parse failure.
    #[error("config: {0}")]
    Config(String),
    /// I/O failure.
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

/// Rendering context: everything a module may inspect.
#[derive(Debug, Clone)]
pub struct Context {
    /// Current working directory.
    pub cwd: PathBuf,
    /// Home directory (for `~` shortening).
    pub home: PathBuf,
    /// User name (from env or passwd fallback).
    pub user: String,
    /// Host name.
    pub host: String,
    /// Command duration in milliseconds (0 = unknown).
    pub cmd_duration_ms: u64,
    /// Whether the last command failed (status module / character).
    pub last_status: i32,
    /// Root-ness of the user (uid 0).
    pub is_root: bool,
}

impl Context {
    /// Build a context from the real environment.
    pub fn from_env() -> Self {
        let cwd = env::current_dir().unwrap_or_else(|_| PathBuf::from("/"));
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("SIGMAOS_HOME").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("/"));
        let user = env::var("USER")
            .or_else(|_| env::var("LOGNAME"))
            .unwrap_or_else(|_| "user".into());
        let host = env::var("HOSTNAME").unwrap_or_else(|_| "localhost".into());
        let cmd_duration_ms = env::var("CMD_DURATION_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let last_status = env::var("LAST_EXIT_CODE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        let uid = libc_getuid();
        Self {
            cwd,
            home,
            user,
            host,
            cmd_duration_ms,
            last_status,
            is_root: uid == 0,
        }
    }
}

fn libc_getuid() -> u32 {
    // SAFETY: getuid has no preconditions.
    unsafe { libc::getuid() }
}

/// A parsed prompt configuration.
#[derive(Debug, Clone)]
pub struct Config {
    /// Top-level format string, e.g. `$all$character`.
    pub format: String,
    /// Per-module overrides keyed by module name.
    pub modules: HashMap<String, ModuleConfig>,
}

/// Per-module config: format string, style, disabled flag, and
/// module-specific options as raw TOML values.
#[derive(Debug, Clone, Default)]
pub struct ModuleConfig {
    /// Module format string.
    pub format: Option<String>,
    /// Style spec like "bold red" / "bg:blue fg:white".
    pub style: Option<String>,
    /// Disabled modules render nothing.
    pub disabled: bool,
    /// Raw options table (truncation_length, etc.).
    pub options: HashMap<String, toml::Value>,
}

impl Config {
    /// Parse TOML config text.
    pub fn parse(text: &str) -> Result<Self, PromptError> {
        let v: toml::Value =
            toml::from_str(text).map_err(|e| PromptError::Config(e.to_string()))?;
        let tbl = v
            .as_table()
            .ok_or_else(|| PromptError::Config("not a table".into()))?;
        let format = tbl
            .get("format")
            .and_then(|f| f.as_str())
            .unwrap_or("$all$character")
            .to_string();
        let mut modules = HashMap::new();
        for (k, val) in tbl {
            if k == "format" {
                continue;
            }
            if let Some(t) = val.as_table() {
                let mut mc = ModuleConfig::default();
                for (mk, mv) in t {
                    match mk.as_str() {
                        "format" => mc.format = mv.as_str().map(|s| s.to_string()),
                        "style" => mc.style = mv.as_str().map(|s| s.to_string()),
                        "disabled" => mc.disabled = mv.as_bool().unwrap_or(false),
                        _ => {
                            mc.options.insert(mk.clone(), mv.clone());
                        }
                    }
                }
                modules.insert(k.clone(), mc);
            }
        }
        Ok(Self { format, modules })
    }

    /// Load config from a path; missing file → defaults.
    pub fn load(path: &Path) -> Result<Self, PromptError> {
        match fs::read_to_string(path) {
            Ok(t) => Self::parse(&t),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self {
                format: "$all$character".into(),
                modules: HashMap::new(),
            }),
            Err(e) => Err(PromptError::Io(e)),
        }
    }

    /// Module config lookup (empty default when absent).
    pub fn module(&self, name: &str) -> ModuleConfig {
        self.modules.get(name).cloned().unwrap_or_default()
    }
}

/// ANSI style spec → escape prefix/suffix.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Style {
    /// SGR parameters joined (e.g. "1;31").
    pub sgr: String,
}

/// Parse a style string into SGR codes. Supports color names,
/// `fg:`/`bg:` prefixes, `bold`, `dimmed`, `italic`, `underline`,
/// `blink`, `reverse`, `strikethrough`, `reset`.
pub fn parse_style(s: &str) -> Style {
    let mut codes: Vec<&str> = Vec::new();
    for tok in s.split_whitespace() {
        let code = match tok {
            "bold" => "1",
            "dimmed" | "faint" => "2",
            "italic" => "3",
            "underline" => "4",
            "blink" => "5",
            "reverse" | "swap" => "7",
            "strikethrough" => "9",
            "reset" => "0",
            "fg:black" => "30",
            "fg:red" => "31",
            "fg:green" => "32",
            "fg:yellow" => "33",
            "fg:blue" => "34",
            "fg:magenta" => "35",
            "fg:cyan" => "36",
            "fg:white" => "37",
            "fg:bright-black" => "90",
            "fg:bright-red" => "91",
            "fg:bright-green" => "92",
            "fg:bright-yellow" => "93",
            "fg:bright-blue" => "94",
            "fg:bright-magenta" => "95",
            "fg:bright-cyan" => "96",
            "fg:bright-white" => "97",
            "bg:black" => "40",
            "bg:red" => "41",
            "bg:green" => "42",
            "bg:yellow" => "43",
            "bg:blue" => "44",
            "bg:magenta" => "45",
            "bg:cyan" => "46",
            "bg:white" => "47",
            "bg:bright-black" => "100",
            "bg:bright-red" => "101",
            "bg:bright-green" => "102",
            "bg:bright-yellow" => "103",
            "bg:bright-blue" => "104",
            "bg:bright-magenta" => "105",
            "bg:bright-cyan" => "106",
            "bg:bright-white" => "107",
            // bare color name = fg
            "black" => "30",
            "red" => "31",
            "green" => "32",
            "yellow" => "33",
            "blue" => "34",
            "magenta" => "35",
            "cyan" => "36",
            "white" => "37",
            "bright-black" => "90",
            "bright-red" => "91",
            "bright-green" => "92",
            "bright-yellow" => "93",
            "bright-blue" => "94",
            "bright-magenta" => "95",
            "bright-cyan" => "96",
            "bright-white" => "97",
            _ => continue,
        };
        codes.push(code);
    }
    Style {
        sgr: codes.join(";"),
    }
}

/// Wrap text in ANSI style; empty style or empty text → text as-is.
pub fn stylize(text: &str, style: &str) -> String {
    if text.is_empty() || style.trim().is_empty() {
        return text.to_string();
    }
    let st = parse_style(style);
    if st.sgr.is_empty() {
        return text.to_string();
    }
    format!("\x1b[{}m{}\x1b[0m", st.sgr, text)
}

// ---------- modules ----------

/// Module names in canonical `$all` order.
pub const ALL_MODULES: &[&str] = &[
    "username",
    "hostname",
    "directory",
    "git_branch",
    "git_status",
    "cmd_duration",
    "line_break",
];

/// Render one module's inner text (before style wrapping).
pub fn module_text(name: &str, ctx: &Context, cfg: &ModuleConfig) -> String {
    match name {
        "username" => {
            let u = cfg
                .options
                .get("style_root")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            if ctx.is_root && u {
                stylize(&ctx.user, cfg.style.as_deref().unwrap_or("bold red"))
            } else {
                stylize(&ctx.user, cfg.style.as_deref().unwrap_or("bold green"))
            }
        }
        "hostname" => {
            let show = cfg
                .options
                .get("ssh_only")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if show && env::var("SSH_CONNECTION").is_err() {
                return String::new();
            }
            stylize(&ctx.host, cfg.style.as_deref().unwrap_or("bold green"))
        }
        "directory" => render_directory(ctx, cfg),
        "git_branch" => render_git_branch(ctx, cfg),
        "git_status" => render_git_status(ctx, cfg),
        "cmd_duration" => render_cmd_duration(ctx, cfg),
        "line_break" => "\n".to_string(),
        "character" => {
            let default_sym = "❯";
            let sym = cfg
                .options
                .get("symbol")
                .and_then(|v| v.as_str())
                .unwrap_or(default_sym);
            let vicmd = cfg
                .options
                .get("vicmd_symbol")
                .and_then(|v| v.as_str())
                .unwrap_or("❮");
            let sym = if env::var("VI_CMD_MODE").is_ok() {
                vicmd
            } else {
                sym
            };
            let style = if ctx.last_status == 0 {
                cfg.style.as_deref().unwrap_or("bold green")
            } else {
                cfg.style.as_deref().unwrap_or("bold red")
            };
            stylize(sym, style)
        }
        _ => String::new(),
    }
}

fn truncation_len(cfg: &ModuleConfig) -> usize {
    cfg.options
        .get("truncation_length")
        .and_then(|v| v.as_integer())
        .map(|n| n.max(1) as usize)
        .unwrap_or(3)
}

fn render_directory(ctx: &Context, cfg: &ModuleConfig) -> String {
    let show = cfg
        .options
        .get("style_root")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    let _ = show;
    let repo_root = find_repo_root(&ctx.cwd);
    let mut path = ctx.cwd.clone();
    // inside repo: show repo-relative? starship shows full logical path;
    // we show ~-shortened absolute with truncation of leading dirs.
    let home_prefix = if ctx.cwd.starts_with(&ctx.home) && ctx.home != Path::new("/") {
        Some(ctx.home.clone())
    } else {
        None
    };
    let logical = if let Some(h) = &home_prefix {
        let mut s = String::from("~");
        if let Ok(rel) = ctx.cwd.strip_prefix(h) {
            for c in rel.components() {
                s.push('/');
                s.push_str(&c.as_os_str().to_string_lossy());
            }
        }
        s
    } else {
        path_to_string(&ctx.cwd)
    };
    let _ = &mut path;
    let _ = repo_root;

    // truncate: keep last N components
    let n = truncation_len(cfg);
    let parts: Vec<&str> = logical.split('/').filter(|s| !s.is_empty()).collect();
    let truncated = parts.len() > n + 1;
    let tail = if truncated {
        &parts[parts.len() - n..]
    } else {
        &parts[..]
    };
    let mut shown = String::new();
    if logical.starts_with('~') {
        shown.push('~');
    } else {
        shown.push('/');
    }
    if truncated {
        shown.push_str("…/");
    }
    shown.push_str(&tail.join("/"));
    let root = ctx.cwd.parent().is_none() || ctx.cwd == Path::new("/");
    let style = if root {
        cfg.style.as_deref().unwrap_or("bold red")
    } else {
        cfg.style.as_deref().unwrap_or("bold cyan")
    };
    stylize(&shown, style)
}

fn path_to_string(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// Find the enclosing git repo root (dir with `.git` entry).
pub fn find_repo_root(dir: &Path) -> Option<PathBuf> {
    let mut cur = Some(dir);
    while let Some(d) = cur {
        if d.join(".git").exists() {
            return Some(d.to_path_buf());
        }
        cur = d.parent();
    }
    None
}

/// Read current branch name from `<root>/.git/HEAD`; handles
/// worktrees (`gitdir:` pointer) and detached HEAD.
pub fn git_branch(root: &Path) -> Option<String> {
    let dotgit = root.join(".git");
    let gitdir = if dotgit.is_dir() {
        dotgit
    } else {
        // worktree/submodule: .git is a file "gitdir: <path>"
        let content = fs::read_to_string(&dotgit).ok()?;
        let p = content.trim().strip_prefix("gitdir:")?.trim();
        let gp = PathBuf::from(p);
        if gp.is_absolute() {
            gp
        } else {
            root.join(gp)
        }
    };
    let head = fs::read_to_string(gitdir.join("HEAD")).ok()?;
    let head = head.trim();
    if let Some(r) = head.strip_prefix("ref: refs/heads/") {
        Some(r.to_string())
    } else if head.starts_with("ref:") {
        // other ref — show short name
        Some(
            head.trim_start_matches("ref: ")
                .rsplit('/')
                .next()?
                .to_string(),
        )
    } else {
        // detached: short sha
        Some(head.chars().take(7).collect())
    }
}

fn render_git_branch(ctx: &Context, cfg: &ModuleConfig) -> String {
    let _ = cfg.options.get("ignore_branches");
    let Some(root) = find_repo_root(&ctx.cwd) else {
        return String::new();
    };
    let Some(branch) = git_branch(&root) else {
        return String::new();
    };
    let sym = cfg
        .options
        .get("symbol")
        .and_then(|v| v.as_str())
        .unwrap_or("git:");
    let text = format!("{sym}{branch}");
    stylize(&text, cfg.style.as_deref().unwrap_or("bold purple"))
}

/// Git status via `git status --porcelain=v1 -b` delegate.
/// Returns (ahead, behind, dirty_count) or None if git unavailable.
pub fn git_status(root: &Path) -> Option<(i64, i64, usize)> {
    let out = std::process::Command::new("git")
        .args(["-C"])
        .arg(root)
        .args(["status", "--porcelain=v1", "-b"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut ahead = 0i64;
    let mut behind = 0i64;
    let mut dirty = 0usize;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("## ") {
            for tok in rest.split(' ') {
                if let Some(a) = tok.strip_prefix("ahead ") {
                    ahead = a.parse().unwrap_or(0);
                } else if let Some(a) = tok.strip_prefix("ahead ").or(tok.strip_prefix("ahead")) {
                    ahead = a.trim_start_matches(',').parse().unwrap_or(ahead);
                }
                if let Some(b) = tok.strip_prefix("behind ") {
                    behind = b.parse().unwrap_or(0);
                }
            }
            // handle "ahead 2, behind 3" combined token form
            if let Some(ab) = rest.split(',').nth(1) {
                if let Some(b) = ab.trim().strip_prefix("behind ") {
                    behind = b.parse().unwrap_or(0);
                }
            }
        } else if !line.trim().is_empty() {
            dirty += 1;
        }
    }
    Some((ahead, behind, dirty))
}

fn render_git_status(ctx: &Context, cfg: &ModuleConfig) -> String {
    let Some(root) = find_repo_root(&ctx.cwd) else {
        return String::new();
    };
    let Some((ahead, behind, dirty)) = git_status(&root) else {
        return String::new();
    };
    let mut parts = Vec::new();
    if ahead > 0 {
        parts.push(format!("↑{ahead}"));
    }
    if behind > 0 {
        parts.push(format!("↓{behind}"));
    }
    if dirty > 0 {
        parts.push(format!("✗{dirty}"));
    }
    if parts.is_empty() {
        return String::new();
    }
    let text = parts.join(" ");
    let style = if dirty > 0 {
        cfg.style.as_deref().unwrap_or("bold yellow")
    } else {
        cfg.style.as_deref().unwrap_or("bold blue")
    };
    stylize(&text, style)
}

fn render_cmd_duration(ctx: &Context, cfg: &ModuleConfig) -> String {
    let min_ms = cfg
        .options
        .get("min_time")
        .and_then(|v| v.as_integer())
        .unwrap_or(500) as u64;
    if ctx.cmd_duration_ms < min_ms {
        return String::new();
    }
    let (val, unit) = if ctx.cmd_duration_ms >= 60_000 {
        (ctx.cmd_duration_ms / 60_000, "m")
    } else if ctx.cmd_duration_ms >= 1000 {
        (ctx.cmd_duration_ms / 1000, "s")
    } else {
        (ctx.cmd_duration_ms, "ms")
    };
    let text = format!("took {val}{unit}");
    stylize(&text, cfg.style.as_deref().unwrap_or("bold yellow"))
}

/// Render the full prompt.
pub fn render(cfg: &Config, ctx: &Context) -> String {
    render_format(&cfg.format, cfg, ctx)
}

/// Render one format string (top-level or a module's `format`).
/// Handles `$module`, `$all`, `[literal](style)` segments, and `$$`
/// escape. Unknown `$name` emits the name literally.
pub fn render_format(fmt: &str, cfg: &Config, ctx: &Context) -> String {
    let mut out = String::new();
    let mut rest = fmt;
    while !rest.is_empty() {
        // find next special char: '$' or '['
        let dollar = rest.find('$');
        let bracket = rest.find('[');
        let (pos, is_dollar) = match (dollar, bracket) {
            (Some(d), Some(b)) => {
                if d < b {
                    (d, true)
                } else {
                    (b, false)
                }
            }
            (Some(d), None) => (d, true),
            (None, Some(b)) => (b, false),
            (None, None) => {
                out.push_str(rest);
                break;
            }
        };
        out.push_str(&rest[..pos]);
        rest = &rest[pos..];
        if is_dollar {
            rest = &rest[1..];
            if rest.starts_with('$') {
                out.push('$');
                rest = &rest[1..];
                continue;
            }
            let boundary = |s: &str| {
                s.chars()
                    .next()
                    .map_or(true, |c| !(c.is_ascii_alphanumeric() || c == '_'))
            };
            if rest.starts_with("all") && boundary(&rest[3..]) {
                for m in ALL_MODULES {
                    let mc = cfg.module(m);
                    if mc.disabled {
                        continue;
                    }
                    out.push_str(&render_module(m, ctx, &mc, cfg));
                }
                rest = rest.strip_prefix("all").unwrap_or(rest);
                continue;
            }
            // longest module-name match
            let mut matched = false;
            for m in ALL_MODULES.iter().chain(std::iter::once(&"character")) {
                if rest.starts_with(*m) && boundary(&rest[m.len()..]) {
                    let mc = cfg.module(m);
                    if !mc.disabled {
                        out.push_str(&render_module(m, ctx, &mc, cfg));
                    }
                    rest = rest.strip_prefix(*m).unwrap_or(rest);
                    matched = true;
                    break;
                }
            }
            if !matched {
                // unknown $name: drop it silently (foreign/extra modules
                // degrade to empty, like disabled modules do)
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if name.is_empty() {
                    out.push('$');
                }
                rest = &rest[name.len()..];
            }
        } else {
            // [literal](style) segment — literal content still
            // interpolates $variables (starship format semantics)
            if let Some(close) = rest.find("](") {
                let literal = &rest[1..close];
                let style_start = close + 2;
                if let Some(end) = rest[style_start..].find(')') {
                    let style = &rest[style_start..style_start + end];
                    let inner = render_format(literal, cfg, ctx);
                    out.push_str(&stylize(&inner, style));
                    rest = &rest[style_start + end + 1..];
                    continue;
                }
            }
            // not a styled segment → literal '['
            out.push('[');
            rest = &rest[1..];
        }
    }
    out
}

/// Render one module honoring its own `format` string when set
/// (module format strings use `$style`-like vars minimally — we
/// support `$output` for the module's default text and `$all`-free
/// plain text with [..](style) segments).
fn render_module(name: &str, ctx: &Context, mc: &ModuleConfig, cfg: &Config) -> String {
    let _ = cfg;
    let default_text = module_text(name, ctx, mc);
    if let Some(fmt) = &mc.format {
        // substitute $output with the module's default text
        let mut s = fmt.clone();
        // starship module formats use $output / $symbol / $style vars;
        // we support $output and pass through styled segments.
        s = s.replace("$output", &default_text);
        s = s.replace("$symbol", "");
        s = s.replace("$style", "");
        return render_format(&s, cfg, ctx);
    }
    default_text
}

/// Resolve config path: SIGMAOS_STARSHIP_CONFIG or ~/.config/starship.toml.
pub fn default_config_path() -> PathBuf {
    if let Ok(p) = env::var("SIGMAOS_STARSHIP_CONFIG") {
        return PathBuf::from(p);
    }
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    home.join(".config/starship.toml")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Context {
        Context {
            cwd: PathBuf::from("/home/user/project"),
            home: PathBuf::from("/home/user"),
            user: "alice".into(),
            host: "testbox".into(),
            cmd_duration_ms: 0,
            last_status: 0,
            is_root: false,
        }
    }

    #[test]
    fn style_parse_colors() {
        let s = parse_style("bold red");
        assert_eq!(s.sgr, "1;31");
        let s = parse_style("fg:blue bg:white");
        assert_eq!(s.sgr, "34;47");
        let s = parse_style("nonsense");
        assert!(s.sgr.is_empty());
    }

    #[test]
    fn stylize_wraps() {
        assert_eq!(stylize("hi", "red"), "\x1b[31mhi\x1b[0m");
        assert_eq!(stylize("hi", ""), "hi");
        assert_eq!(stylize("", "red"), "");
    }

    #[test]
    fn config_parse_defaults() {
        let c = Config::parse("format = \"$directory$character\"\n").unwrap();
        assert_eq!(c.format, "$directory$character");
        assert!(!c.module("directory").disabled);
    }

    #[test]
    fn config_module_overrides() {
        let c = Config::parse(
            "format = \"$directory\"\n[directory]\ntruncation_length = 1\ndisabled = false\n",
        )
        .unwrap();
        let m = c.module("directory");
        assert_eq!(m.options["truncation_length"].as_integer(), Some(1));
    }

    #[test]
    fn directory_renders_home() {
        let mut c = ctx();
        c.cwd = PathBuf::from("/home/user/src/app");
        let cfg = Config::parse("format = \"$directory\"\n").unwrap();
        let out = render(&cfg, &c);
        assert!(out.contains("~/src/app"), "got: {out}");
    }

    #[test]
    fn directory_truncates() {
        let mut c = ctx();
        c.cwd = PathBuf::from("/a/b/c/d/e/f");
        c.home = PathBuf::from("/nonexistent-home");
        let cfg =
            Config::parse("format = \"$directory\"\n[directory]\ntruncation_length = 2\n").unwrap();
        let out = render(&cfg, &c);
        assert!(out.contains('…'), "got: {out}");
        assert!(out.contains("e/f"), "got: {out}");
    }

    #[test]
    fn git_branch_fixture() {
        let dir = std::env::temp_dir().join(format!("star-fix-{}", std::process::id()));
        let git = dir.join(".git");
        fs::create_dir_all(&git).unwrap();
        fs::write(git.join("HEAD"), "ref: refs/heads/main\n").unwrap();
        let mut c = ctx();
        c.cwd = dir.clone();
        let cfg = Config::parse("format = \"$git_branch\"\n").unwrap();
        let out = render(&cfg, &c);
        assert!(out.contains("main"), "got: {out}");
        // detached
        fs::write(git.join("HEAD"), "0123456789abcdef\n").unwrap();
        let out = render(&cfg, &c);
        assert!(out.contains("0123456"), "got: {out}");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn character_and_username() {
        let c = ctx();
        let cfg = Config::parse("format = \"$username$character\"\n").unwrap();
        let out = render(&cfg, &c);
        assert!(out.contains("alice"), "got: {out}");
        assert!(out.contains('❯'), "got: {out}");
    }

    #[test]
    fn cmd_duration_threshold() {
        let mut c = ctx();
        c.cmd_duration_ms = 100;
        let cfg = Config::parse("format = \"$cmd_duration\"\n").unwrap();
        assert_eq!(render(&cfg, &c), "");
        c.cmd_duration_ms = 2500;
        let out = render(&cfg, &c);
        assert!(out.contains("2s"), "got: {out}");
    }

    #[test]
    fn disabled_module_skipped() {
        let c = ctx();
        let cfg = Config::parse("format = \"$username$hostname\"\n[hostname]\ndisabled = true\n")
            .unwrap();
        let out = render(&cfg, &c);
        assert!(out.contains("alice"));
        assert!(!out.contains("testbox"), "got: {out}");
    }

    #[test]
    fn all_format_renders_modules() {
        let c = ctx();
        let cfg = Config::parse("format = \"$all$character\"\n").unwrap();
        let out = render(&cfg, &c);
        assert!(out.contains("alice"), "got: {out}");
        assert!(out.contains('❯'), "got: {out}");
    }

    #[test]
    fn bad_config_errors() {
        assert!(Config::parse("not = [valid").is_err());
    }

    #[test]
    fn missing_config_defaults() {
        let c = Config::load(Path::new("/nonexistent-starship.toml")).unwrap();
        assert_eq!(c.format, "$all$character");
    }
}
