#![forbid(unsafe_code)]
//! sigmaos-aether-nvim — Neovim plugin/theme manager for SigmaOS.
//!
//! Manages plugins under the SigmaOS Neovim data dir using native
//! packages (`pack/*/start`) so no plugin manager is required.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn home() -> PathBuf {
    env::var_os("HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

fn data_dir() -> PathBuf {
    env::var_os("SIGMAOS_NVIM_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".local/share/nvim"))
}

fn pack_dir() -> PathBuf {
    data_dir().join("site/pack/sigmaos/start")
}

fn which(prog: &str) -> bool {
    env::var_os("PATH")
        .map(|p| env::split_paths(&p).any(|d| d.join(prog).is_file()))
        .unwrap_or(false)
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-aether-nvim <command> [args]");
    eprintln!("commands:");
    eprintln!("  init                 create SigmaOS nvim directories");
    eprintln!("  link <path> [name]   symlink a plugin/theme into pack/start");
    eprintln!("  unlink <name>        remove a linked plugin");
    eprintln!("  list                 list managed plugins");
    eprintln!("  status               show nvim + plugin state");
    exit(2);
}

fn plugin_dir(name: &str) -> PathBuf {
    pack_dir().join(name)
}

fn link(args: &[String]) -> i32 {
    let Some(src) = args.get(1) else {
        eprintln!("sigmaos-aether-nvim: missing plugin path");
        return 2;
    };
    let src_path = PathBuf::from(src);
    if !src_path.is_dir() {
        eprintln!("sigmaos-aether-nvim: not a directory: {src}");
        return 1;
    }
    let name = args
        .get(2)
        .cloned()
        .or_else(|| src_path.file_name().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "plugin".into());
    let dest = plugin_dir(&name);
    if dest.exists() || dest.symlink_metadata().is_ok() {
        eprintln!("sigmaos-aether-nvim: already exists: {name}");
        return 1;
    }
    if let Err(e) = fs::create_dir_all(pack_dir()) {
        eprintln!("sigmaos-aether-nvim: cannot create pack dir: {e}");
        return 1;
    }
    #[cfg(unix)]
    match std::os::unix::fs::symlink(&src_path, &dest) {
        Ok(()) => {
            println!("linked {name} -> {}", src_path.display());
            0
        }
        Err(e) => {
            eprintln!("sigmaos-aether-nvim: symlink failed: {e}");
            1
        }
    }
    #[cfg(not(unix))]
    {
        eprintln!("sigmaos-aether-nvim: symlinks require unix");
        1
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let code = match args[0].as_str() {
        "init" => {
            for d in [data_dir(), pack_dir()] {
                match fs::create_dir_all(&d) {
                    Ok(()) => println!("ok {}", d.display()),
                    Err(e) => {
                        eprintln!("sigmaos-aether-nvim: {}: {e}", d.display());
                        exit(1);
                    }
                }
            }
            0
        }
        "link" => link(&args),
        "unlink" => {
            let Some(name) = args.get(1) else {
                eprintln!("sigmaos-aether-nvim: missing name");
                exit(2);
            };
            let dest = plugin_dir(name);
            match fs::remove_file(&dest) {
                Ok(()) => println!("unlinked {name}"),
                Err(e) if dest.symlink_metadata().is_err() => {
                    eprintln!("sigmaos-aether-nvim: not found: {name}");
                    exit(1);
                }
                Err(e) => {
                    eprintln!("sigmaos-aether-nvim: {e}");
                    exit(1);
                }
            }
            0
        }
        "list" => {
            let mut found = false;
            if let Ok(rd) = fs::read_dir(pack_dir()) {
                for e in rd.flatten() {
                    found = true;
                    println!("  {}", e.file_name().to_string_lossy());
                }
            }
            if !found {
                println!("no plugins managed ({} )", pack_dir().display());
            }
            0
        }
        "status" => {
            println!("nvim: {}", if which("nvim") { "found" } else { "missing" });
            println!("pack dir: {}", pack_dir().display());
            println!("pack dir exists: {}", pack_dir().is_dir());
            if !which("nvim") {
                1
            } else {
                0
            }
        }
        other => {
            eprintln!("sigmaos-aether-nvim: unknown command: {other}");
            usage();
        }
    };
    exit(code);
}
