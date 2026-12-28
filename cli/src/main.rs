//! pwr: powerOS unified software interface.

mod backends;
mod hostpkgs;
mod routing;

use routing::Backend;
use std::process::Command;

const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = "\
pwr: powerOS unified package and update interface

Usage:
  pwr install [--host|--ubuntu|--dev|--flatpak|--snap] <package>...
  pwr upgrade [--no-containers]
  pwr host list | add <package> | remove <package>
  pwr search <term>
  pwr status
  pwr version
  pwr help

Backends:
  host      system packages -> host image (bootc)
  ubuntu    dev packages    -> Ubuntu 26.04 container (apt inside)
  flatpak   applications    -> Flathub (default)
  snap      applications    -> Snap store

Options:
  -n, --dry-run   print backend commands without running them

Examples:
  pwr install firefox              routes to Flatpak
  pwr install gcc                  routes to Ubuntu container
  pwr install --snap firefox       forces Snap
  pwr install --dev ripgrep        forces Ubuntu container
  pwr install --host kernel        records a host package for the next image build
  pwr upgrade --dry-run            shows the upgrade plan
  pwr search image editor
  pwr status";

fn cmd_install(packages: &[String], override_backend: Option<&str>, dry_run: bool) -> i32 {
    for package in packages {
        let r = match routing::route(package, override_backend) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("pwr: {e}");
                return 2;
            }
        };

        println!("pwr: {} -> {} ({})", r.package, r.backend.as_str(), r.reason);
        if r.backend == Backend::Host {
            let state = hostpkgs::state_file();
            if dry_run {
                println!("[dry-run] add {} to {}", r.package, state.display());
            } else {
                match hostpkgs::add(&r.package) {
                    Ok(true) => println!("pwr: recorded {} in {}", r.package, state.display()),
                    Ok(false) => println!("pwr: {} is already in {}", r.package, state.display()),
                    Err(e) => {
                        eprintln!("pwr: {e}");
                        return 1;
                    }
                }
            }
            println!("{}", backends::explain_host(&r.package));
            continue;
        }

        let plan = backends::command_for(&r);
        let code = backends::run(&plan, dry_run);
        if code != 0 {
            return code;
        }
    }
    0
}

fn upgrade_steps(containers: bool) -> Vec<(&'static str, Vec<String>)> {
    let mut steps: Vec<(&'static str, Vec<String>)> = vec![
        ("host image", vec!["bootc".into(), "upgrade".into()]),
        ("flatpaks", vec!["flatpak".into(), "update".into(), "-y".into()]),
        ("snaps", vec!["snap".into(), "refresh".into()]),
    ];
    if containers {
        steps.push((
            "ubuntu container",
            vec!["docker".into(), "pull".into(), backends::UBUNTU_IMAGE.into()],
        ));
        steps.push((
            "desktop container",
            vec!["docker".into(), "pull".into(), backends::DESKTOP_IMAGE.into()],
        ));
    }
    steps
}

fn cmd_upgrade(dry_run: bool, containers: bool) -> i32 {
    for (label, argv) in upgrade_steps(containers) {
        if !dry_run && backends::which(&argv[0]).is_none() {
            println!("pwr: skip {label}: {} not found", argv[0]);
            continue;
        }
        println!("pwr: upgrade {label}");
        let code = backends::run(&argv, dry_run);
        if code != 0 && !dry_run {
            eprintln!("pwr: upgrade failed at step: {label}");
            return code;
        }
    }
    0
}

fn cmd_search(term: &str, dry_run: bool) -> i32 {
    let tools: Vec<(&str, Vec<String>)> = vec![
        ("flatpak", vec!["flatpak".into(), "search".into(), term.into()]),
        ("snap", vec!["snap".into(), "find".into(), term.into()]),
        (
            "ubuntu",
            vec![
                "docker".into(),
                "run".into(),
                "--rm".into(),
                backends::UBUNTU_IMAGE.into(),
                "apt-cache".into(),
                "search".into(),
                term.into(),
            ],
        ),
        ("host", vec!["dnf".into(), "search".into(), term.into()]),
    ];

    let mut any_ran = false;
    for (label, argv) in tools {
        if backends::which(&argv[0]).is_none() {
            continue;
        }
        any_ran = true;
        println!("== {label} ==");
        if dry_run {
            println!("[dry-run] {}", argv.join(" "));
        } else {
            let _ = Command::new(&argv[0]).args(&argv[1..]).status();
        }
    }

    if !any_ran {
        println!("pwr: no backend tools found (flatpak, snap, docker, dnf)");
    }
    0
}

fn host_image_version() -> String {
    if let Ok(text) = std::fs::read_to_string("/etc/os-release") {
        for line in text.lines() {
            if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                return rest.trim().trim_matches('"').to_string();
            }
        }
    }
    "unknown".to_string()
}

fn uname(flag: &str) -> String {
    Command::new("uname")
        .arg(flag)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn cmd_status() -> i32 {
    println!("powerOS pwr {VERSION}");
    println!("host image: {}", host_image_version());
    println!("kernel:     {} ({})", uname("-r"), uname("-m"));

    let pwr_path = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "unknown".to_string());
    println!("pwr:        {pwr_path}");

    for name in ["docker", "containerd", "nerdctl", "flatpak", "snap", "powerbox", "powercpu"] {
        let state = if backends::which(name).is_some() {
            "ok"
        } else {
            "not found"
        };
        println!("{:<12}{}", format!("{name}:"), state);
    }

    if backends::which("powerbox").is_some() {
        println!("\npowerbox containers:");
        let _ = Command::new("powerbox").arg("list").status();
    }
    0
}

fn cmd_host(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        None | Some("list") => {
            let packages = hostpkgs::list();
            let state = hostpkgs::state_file();
            if packages.is_empty() {
                println!("pwr: no host packages recorded in {}", state.display());
            } else {
                println!("Host packages recorded in {}:", state.display());
                for package in packages {
                    println!("  {package}");
                }
                println!("\nRebuild the host image with 'make base', then run 'pwr upgrade'.");
            }
            0
        }
        Some("add") => {
            if args.len() < 2 {
                eprintln!("pwr: host add needs at least one package");
                return 2;
            }
            let state = hostpkgs::state_file();
            for package in &args[1..] {
                match hostpkgs::add(package) {
                    Ok(true) => println!("pwr: recorded {} in {}", package, state.display()),
                    Ok(false) => println!("pwr: {} is already in {}", package, state.display()),
                    Err(e) => {
                        eprintln!("pwr: {e}");
                        return 2;
                    }
                }
            }
            0
        }
        Some("remove") => {
            if args.len() < 2 {
                eprintln!("pwr: host remove needs at least one package");
                return 2;
            }
            let state = hostpkgs::state_file();
            for package in &args[1..] {
                match hostpkgs::remove(package) {
                    Ok(true) => println!("pwr: removed {} from {}", package, state.display()),
                    Ok(false) => println!("pwr: {} is not in {}", package, state.display()),
                    Err(e) => {
                        eprintln!("pwr: {e}");
                        return 2;
                    }
                }
            }
            0
        }
        Some(other) => {
            eprintln!("pwr: unknown host subcommand: {other}");
            2
        }
    }
}

fn run_cli(args: &[String], dry_run: bool) -> i32 {
    match args.first().map(String::as_str) {
        None | Some("help") | Some("-h") | Some("--help") => {
            println!("{HELP}");
            0
        }
        Some("version") | Some("--version") => {
            println!("pwr {VERSION}");
            0
        }
        Some("status") => cmd_status(),
        Some("upgrade") => {
            let mut containers = true;
            for a in &args[1..] {
                match a.as_str() {
                    "--no-containers" => containers = false,
                    other => {
                        eprintln!("pwr: unknown option for upgrade: {other}");
                        return 2;
                    }
                }
            }
            cmd_upgrade(dry_run, containers)
        }
        Some("host") => cmd_host(&args[1..]),
        Some("search") => match args.get(1) {
            Some(term) => cmd_search(term, dry_run),
            None => {
                eprintln!("pwr: search needs a term");
                2
            }
        },
        Some("install") => {
            let mut override_flag: Option<&str> = None;
            let mut packages: Vec<String> = Vec::new();
            for a in &args[1..] {
                let flag = match a.as_str() {
                    "--host" => Some("host"),
                    "--ubuntu" | "--dev" => Some("ubuntu"),
                    "--flatpak" => Some("flatpak"),
                    "--snap" => Some("snap"),
                    _ => None,
                };
                if let Some(f) = flag {
                    if let Some(prev) = override_flag {
                        if prev != f {
                            eprintln!("pwr: choose only one backend flag");
                            return 2;
                        }
                    }
                    override_flag = Some(f);
                } else if a.starts_with('-') {
                    eprintln!("pwr: unknown option for install: {a}");
                    return 2;
                } else {
                    packages.push(a.clone());
                }
            }
            if packages.is_empty() {
                eprintln!("pwr: install needs at least one package");
                return 2;
            }
            cmd_install(&packages, override_flag, dry_run)
        }
        Some(other) => {
            eprintln!("pwr: unknown command: {other}");
            eprintln!("Run 'pwr help'.");
            2
        }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let dry_run = raw.iter().any(|a| a == "-n" || a == "--dry-run");
    let args: Vec<String> = raw
        .into_iter()
        .filter(|a| a != "-n" && a != "--dry-run")
        .collect();

    std::process::exit(run_cli(&args, dry_run));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upgrade_steps_cover_host_flatpak_and_snap() {
        let labels: Vec<&str> = upgrade_steps(false).iter().map(|(l, _)| *l).collect();
        assert_eq!(labels, vec!["host image", "flatpaks", "snaps"]);
    }

    #[test]
    fn upgrade_steps_add_both_container_images() {
        let steps = upgrade_steps(true);
        let labels: Vec<&str> = steps.iter().map(|(l, _)| *l).collect();
        assert!(labels.contains(&"ubuntu container"));
        assert!(labels.contains(&"desktop container"));
        assert!(steps.iter().any(|(_, a)| a == &vec![
            "docker".to_string(),
            "pull".to_string(),
            backends::UBUNTU_IMAGE.to_string()
        ]));
        assert!(steps.iter().any(|(_, a)| a == &vec![
            "docker".to_string(),
            "pull".to_string(),
            backends::DESKTOP_IMAGE.to_string()
        ]));
    }
}
