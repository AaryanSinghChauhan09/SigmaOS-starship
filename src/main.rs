//! sigmaos-starship — shell prompt CLI.

#![forbid(unsafe_code)]

use sigmaos_starship_lib as star;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
sigmaos-starship — print a configurable shell prompt

Usage: sigmaos-starship [OPTIONS]

Options:
      --config PATH    config TOML file (default:
                       $SIGMAOS_STARSHIP_CONFIG or ~/.config/starship.toml)
      --print-config   print default config and exit
  -p, --path PATH      prompt for PATH instead of cwd
      --help           show this help
      --version        print version

Environment hooks (used by shell integration):
  CMD_DURATION_MS     last command duration in ms
  LAST_EXIT_CODE      last command exit status
  VI_CMD_MODE         set → show vim-command-mode character
  SIGMAOS_STARSHIP_CONFIG  config file override
";

const DEFAULT_CONFIG: &str = r#"# sigmaos-starship default configuration
format = "$all$character"

[directory]
truncation_length = 3

[git_branch]
symbol = "git:"

[git_status]
# shows ↑ahead ↓behind ✗dirty when inside a repo

[cmd_duration]
min_time = 500

[character]
symbol = "❯"
vicmd_symbol = "❮"
"#;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut config_path = star::default_config_path();
    let mut prompt_path: Option<PathBuf> = None;
    let mut print_config = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "--version" => {
                println!("sigmaos-starship {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--config" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("sigmaos-starship: --config requires a path");
                    return ExitCode::from(2);
                };
                config_path = PathBuf::from(v);
            }
            "--print-config" => print_config = true,
            "-p" | "--path" => {
                i += 1;
                let Some(v) = args.get(i) else {
                    eprintln!("sigmaos-starship: -p requires a path");
                    return ExitCode::from(2);
                };
                prompt_path = Some(PathBuf::from(v));
            }
            other => {
                eprintln!("sigmaos-starship: unknown option: {other}");
                return ExitCode::from(2);
            }
        }
        i += 1;
    }

    if print_config {
        print!("{DEFAULT_CONFIG}");
        return ExitCode::SUCCESS;
    }

    let cfg = match star::Config::load(&config_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("sigmaos-starship: {e}");
            return ExitCode::from(2);
        }
    };

    let mut ctx = star::Context::from_env();
    if let Some(p) = prompt_path {
        ctx.cwd = p;
    }

    print!("{}", star::render(&cfg, &ctx));
    ExitCode::SUCCESS
}
