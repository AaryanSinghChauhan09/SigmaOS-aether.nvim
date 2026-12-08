// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Aether Neovim CLI

use aether_nvim::{AetherNvim, InstallEvent, LoadType, Plugin, PluginSource, Theme};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    AetherNvim::state_path()
}

fn load() -> AetherNvim {
    let path = state_path();
    if path.exists() {
        if let Ok(m) = AetherNvim::load_from(&path) {
            return m;
        }
    }
    AetherNvim::new()
}

fn save(m: &AetherNvim) -> Result<(), String> {
    m.save_to(&state_path())
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-aether-nvim <command> [args]");
    eprintln!("commands:");
    eprintln!("  add-plugin <id> <name> <repo> <branch> <source> <load>");
    eprintln!("  remove-plugin <id>");
    eprintln!("  list-plugins");
    eprintln!("  add-theme <id> <name> <bg> <fg>");
    eprintln!("  remove-theme <id>");
    eprintln!("  list-themes");
    eprintln!("  add-install-event <id> <plugin_id> <action>");
    eprintln!("  list-install-events");
    eprintln!("  path");
    exit(2);
}

fn parse_plugin_source(s: &str) -> PluginSource {
    match s.to_lowercase().as_str() {
        "github" => PluginSource::GitHub,
        "git" => PluginSource::Git,
        "local" => PluginSource::Local,
        _ => PluginSource::Git,
    }
}

fn parse_load_type(s: &str) -> LoadType {
    match s.to_lowercase().as_str() {
        "start" => LoadType::Start,
        "lazy" => LoadType::Lazy,
        "filetype" => LoadType::Filetype,
        "cmd" => LoadType::Cmd,
        _ => LoadType::Lazy,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add-plugin" => {
                if args.len() != 7 {
                    return Err("usage: sigmaos-aether-nvim add-plugin <id> <name> <repo> <branch> <source> <load>".into());
                }
                let plugin = Plugin {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    repository: args[3].clone(),
                    branch: args[4].clone(),
                    source: parse_plugin_source(&args[5]),
                    load_type: parse_load_type(&args[6]),
                    enabled: true,
                    config: String::new(),
                };
                mgr.add_plugin(plugin).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added plugin '{}'", args[1]);
            }
            "remove-plugin" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-aether-nvim remove-plugin <id>".into());
                }
                mgr.remove_plugin(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed plugin '{}'", args[1]);
            }
            "list-plugins" => {
                for p in mgr.list_plugins() {
                    println!(
                        "{} — {} — {} — {} — {:?} — {:?}",
                        p.id, p.name, p.repository, p.branch, p.source, p.load_type
                    );
                }
                println!("count: {}", mgr.plugin_count());
            }
            "add-theme" => {
                if args.len() != 5 {
                    return Err("usage: sigmaos-aether-nvim add-theme <id> <name> <bg> <fg>".into());
                }
                let theme = Theme {
                    id: args[1].clone(),
                    name: args[2].clone(),
                    background: args[3].clone(),
                    foreground: args[4].clone(),
                    enabled: true,
                };
                mgr.add_theme(theme).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added theme '{}'", args[1]);
            }
            "remove-theme" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-aether-nvim remove-theme <id>".into());
                }
                mgr.remove_theme(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed theme '{}'", args[1]);
            }
            "list-themes" => {
                for t in mgr.list_themes() {
                    println!(
                        "{} — {} — bg={} fg={}",
                        t.id, t.name, t.background, t.foreground
                    );
                }
                println!("count: {}", mgr.theme_count());
            }
            "add-install-event" => {
                if args.len() != 4 {
                    return Err(
                        "usage: sigmaos-aether-nvim add-install-event <id> <plugin_id> <action>"
                            .into(),
                    );
                }
                let event = InstallEvent {
                    id: args[1].clone(),
                    plugin_id: args[2].clone(),
                    action: args[3].clone(),
                    timestamp: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs(),
                };
                mgr.add_install_event(event);
                save(&mgr)?;
                println!("added install event '{}'", args[1]);
            }
            "list-install-events" => {
                for e in mgr.list_install_events() {
                    println!(
                        "{} — plugin={} — {} — {}",
                        e.id, e.plugin_id, e.action, e.timestamp
                    );
                }
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-aether-nvim: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
