//! sigmaos-xapp — per-application defaults CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_xapp::AppDefaults`. Persists to
//! `$XDG_STATE_HOME/sigmaos/app-defaults.json`.

use sigmaos_xapp::AppDefaults;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/app-defaults.json")
}

fn load() -> AppDefaults {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(d) = AppDefaults::from_json(&text) {
                return d;
            }
        }
    }
    AppDefaults::new()
}

fn save(d: &AppDefaults) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(&path, d.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-xapp <command> [args]");
    eprintln!("commands:");
    eprintln!("  set <app> <key> <value>");
    eprintln!("  get <app> <key>");
    eprintln!("  unset <app> <key>");
    eprintln!("  keys <app>");
    eprintln!("  list                  registered apps");
    eprintln!("  reset <app>           remove all defaults for app");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "set" => {
                if args.len() != 4 {
                    return Err("usage: sigmaos-xapp set <app> <key> <value>".into());
                }
                let mut d = load();
                d.set(&args[1], &args[2], &args[3])
                    .map_err(|e| e.to_string())?;
                save(&d)?;
                println!("set {}={}", args[2], args[3]);
            }
            "get" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-xapp get <app> <key>".into());
                }
                match load().get(&args[1], &args[2]) {
                    Some(v) => println!("{v}"),
                    None => return Err(format!("no value for {}/{}", args[1], args[2])),
                }
            }
            "unset" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-xapp unset <app> <key>".into());
                }
                let mut d = load();
                match d.remove(&args[1], &args[2]) {
                    Some(_) => {
                        save(&d)?;
                        println!("unset {}.{}", args[1], args[2]);
                    }
                    None => return Err(format!("no value for {}/{}", args[1], args[2])),
                }
            }
            "keys" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xapp keys <app>".into());
                }
                for k in load().keys(&args[1]) {
                    println!("{k}");
                }
            }
            "list" => {
                for a in load().apps() {
                    println!("{a}");
                }
            }
            "reset" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xapp reset <app>".into());
                }
                let mut d = load();
                if d.remove_app(&args[1]).is_some() {
                    save(&d)?;
                    println!("reset {}", args[1]);
                } else {
                    return Err(format!("no defaults for {}", args[1]));
                }
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-xapp: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
