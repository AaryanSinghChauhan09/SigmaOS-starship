//! CLI-level tests for sigmaos-starship (AAA).

use std::fs;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_sigmaos-starship")
}

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("star-{tag}-{}", std::process::id()));
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn help_and_version() {
    assert!(Command::new(bin())
        .arg("--help")
        .output()
        .unwrap()
        .status
        .success());
    assert!(Command::new(bin())
        .arg("--version")
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn prints_prompt_default() {
    let d = tmpdir("def");
    let out = Command::new(bin())
        .args(["-p", d.to_str().unwrap()])
        .env("HOME", "/nonexistent-home-xyz")
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains('❯'), "got: {s}");
}

#[test]
fn custom_config_minimal() {
    let d = tmpdir("cfg");
    let cfg = d.join("star.toml");
    fs::write(&cfg, "format = \"$directory|$character\\n\"\n").unwrap();
    let sub = d.join("subdir");
    fs::create_dir_all(&sub).unwrap();
    let out = Command::new(bin())
        .args([
            "--config",
            cfg.to_str().unwrap(),
            "-p",
            sub.to_str().unwrap(),
        ])
        .env("HOME", "/nonexistent-home-xyz")
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    assert!(s.contains('|'), "got: {s}");
    assert!(s.contains('❯'), "got: {s}");
}

#[test]
fn bad_config_exit_two() {
    let d = tmpdir("bad");
    let cfg = d.join("bad.toml");
    fs::write(&cfg, "this is = [not toml").unwrap();
    let out = Command::new(bin())
        .args(["--config", cfg.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn print_config_exits_zero() {
    let out = Command::new(bin()).arg("--print-config").output().unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("format"));
}

#[test]
fn unknown_option_fails() {
    let out = Command::new(bin()).arg("--bogus").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
