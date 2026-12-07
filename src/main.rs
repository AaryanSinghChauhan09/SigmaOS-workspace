#![forbid(unsafe_code)]
//! sigmaos-workspace — SigmaOS cargo workspace manager.

use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn workspace_root() -> PathBuf {
    if let Some(d) = env::var_os("SIGMAOS_WORKSPACE") {
        return PathBuf::from(d);
    }
    let mut dir = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    loop {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file() {
            if let Ok(text) = std::fs::read_to_string(&manifest) {
                if text.contains("[workspace]") {
                    return dir;
                }
            }
        }
        if !dir.pop() {
            return PathBuf::from(".");
        }
    }
}

fn cargo(args: &[&str]) -> i32 {
    let root = workspace_root();
    match Command::new("cargo")
        .arg("-C")
        .arg(&root)
        .args(args)
        .status()
    {
        Ok(s) => s.code().unwrap_or(1),
        Err(e) => {
            eprintln!("sigmaos-workspace: cargo failed: {e}");
            1
        }
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-workspace <command> [args]");
    eprintln!("commands:");
    eprintln!("  members    list workspace members");
    eprintln!("  build      cargo build --workspace");
    eprintln!("  test       cargo test --workspace");
    eprintln!("  clippy     cargo clippy --workspace");
    eprintln!("  metadata   cargo metadata output");
    exit(2);
}

fn members() -> i32 {
    let root = workspace_root();
    let manifest = root.join("Cargo.toml");
    let Ok(text) = std::fs::read_to_string(&manifest) else {
        eprintln!("sigmaos-workspace: no Cargo.toml at {}", root.display());
        return 1;
    };
    let mut in_members = false;
    let mut count = 0;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_members = t == "[workspace]" || t.starts_with("members");
        }
        if in_members && t.starts_with('"') {
            println!("  {}", t.trim_matches(|c| c == '"' || c == ','));
            count += 1;
        }
    }
    if count == 0 {
        println!("no members found in {}", manifest.display());
    }
    0
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let code = match args[0].as_str() {
        "members" => members(),
        "build" => cargo(&["build", "--workspace"]),
        "test" => cargo(&["test", "--workspace"]),
        "clippy" => cargo(&["clippy", "--workspace", "--", "-D", "warnings"]),
        "metadata" => cargo(&["metadata", "--format-version", "1"]),
        other => {
            eprintln!("sigmaos-workspace: unknown command: {other}");
            usage();
        }
    };
    exit(code);
}
