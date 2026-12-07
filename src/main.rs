//! ly — SigmaOS TTY display manager config tool.
//!
//! Usage:
//!   ly parse|list|render [file]   Parse/inspect ly.cfg
//!   ly check <file>                Validate (require cmd=)
//!
//! Default file: /etc/ly/ly.cfg or ~/.config/ly/ly.cfg.

use sigmaos_ly::lycfg::LyConfig;
use std::path::PathBuf;
use std::process::ExitCode;

fn default_path() -> PathBuf {
    for p in ["/etc/ly/ly.cfg"] {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return pb;
        }
    }
    if let Ok(h) = std::env::var("HOME") {
        return PathBuf::from(h).join(".config/ly/ly.cfg");
    }
    PathBuf::from("ly.cfg")
}

fn usage() -> ! {
    eprintln!("usage: ly parse|list|render|check [file]");
    std::process::exit(2);
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let path = args.get(1).map(PathBuf::from).unwrap_or_else(default_path);
    let require_cmd = cmd.as_str() == "check";

    match cmd.as_str() {
        "parse" | "check" => match LyConfig::load(&path, require_cmd) {
            Ok(cfg) => {
                println!("ok: {} keys", cfg.len());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ly: {e}");
                ExitCode::FAILURE
            }
        },
        "list" => match LyConfig::load(&path, false) {
            Ok(cfg) => {
                for (k, v) in cfg.iter() {
                    println!("{k} = {v}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ly: {e}");
                ExitCode::FAILURE
            }
        },
        "render" => match LyConfig::load(&path, false) {
            Ok(cfg) => {
                print!("{}", cfg.render());
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("ly: {e}");
                ExitCode::FAILURE
            }
        },
        _ => usage(),
    }
}
