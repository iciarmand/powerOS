//! Build and run backend commands.

use crate::routing::{Backend, Route};
use std::env;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

pub const UBUNTU_IMAGE: &str = "localhost/poweros/ubuntu:26.04";
pub const DESKTOP_IMAGE: &str = "localhost/poweros/desktop:latest";

/// Find an executable program on PATH.
pub fn which(program: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let candidate = dir.join(program);
        if let Ok(meta) = std::fs::metadata(&candidate) {
            if meta.is_file() && meta.permissions().mode() & 0o111 != 0 {
                return Some(candidate);
            }
        }
    }
    None
}

/// Return the argv for a route. No side effects.
pub fn command_for(route: &Route) -> Vec<String> {
    let pkg = route.package.clone();
    match route.backend {
        Backend::Flatpak => vec![
            "flatpak".into(),
            "install".into(),
            "-y".into(),
            "--noninteractive".into(),
            "flathub".into(),
            pkg,
        ],
        Backend::Snap => vec!["snap".into(), "install".into(), pkg],
        Backend::Ubuntu => {
            if which("powerbox").is_some() {
                vec![
                    "powerbox".into(),
                    "enter".into(),
                    UBUNTU_IMAGE.into(),
                    "--".into(),
                    "sudo".into(),
                    "apt-get".into(),
                    "install".into(),
                    "-y".into(),
                    pkg,
                ]
            } else {
                vec![
                    "docker".into(),
                    "run".into(),
                    "--rm".into(),
                    "-it".into(),
                    UBUNTU_IMAGE.into(),
                    "sudo".into(),
                    "apt-get".into(),
                    "install".into(),
                    "-y".into(),
                    pkg,
                ]
            }
        }
        // Host rootfs is immutable: RPMs must be baked into the image.
        Backend::Host => vec!["bootc".into(), "upgrade".into()],
    }
}

pub fn explain_host(package: &str) -> String {
    format!(
        "'{package}' is a host package. The host rootfs is immutable, so it \
         cannot be installed at runtime. pwr records host packages in \
         /var/lib/poweros/host-packages.txt. Rebuild the host image with \
         'make base', then run 'pwr upgrade'."
    )
}

/// Run a backend command. Returns the exit code.
pub fn run(argv: &[String], dry_run: bool) -> i32 {
    if dry_run {
        println!("[dry-run] {}", argv.join(" "));
        return 0;
    }
    if argv.is_empty() {
        return 2;
    }
    match Command::new(&argv[0]).args(&argv[1..]).status() {
        Ok(status) => status.code().unwrap_or(1),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!("pwr: command not found: {}", argv[0]);
            127
        }
        Err(e) => {
            eprintln!("pwr: {}: {e}", argv[0]);
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route(backend: Backend, package: &str) -> Route {
        Route {
            backend,
            package: package.to_string(),
            reason: String::new(),
        }
    }

    #[test]
    fn flatpak_command() {
        let argv = command_for(&route(Backend::Flatpak, "firefox"));
        assert_eq!(&argv[..2], &["flatpak", "install"]);
        assert!(argv.contains(&"firefox".to_string()));
    }

    #[test]
    fn snap_command() {
        let argv = command_for(&route(Backend::Snap, "firefox"));
        assert_eq!(argv, vec!["snap", "install", "firefox"]);
    }

    #[test]
    fn host_command_is_bootc_upgrade() {
        let argv = command_for(&route(Backend::Host, "kernel"));
        assert_eq!(argv, vec!["bootc", "upgrade"]);
    }

    #[test]
    fn ubuntu_command_uses_apt_inside_container() {
        let argv = command_for(&route(Backend::Ubuntu, "gcc"));
        assert!(argv.iter().any(|a| a == "apt-get"));
        assert!(argv.iter().any(|a| a == "gcc"));
        assert!(argv.iter().any(|a| a == UBUNTU_IMAGE));
    }

    #[test]
    fn dry_run_prints_and_succeeds() {
        let argv = vec!["snap".to_string(), "install".to_string(), "firefox".to_string()];
        assert_eq!(run(&argv, true), 0);
    }

    #[test]
    fn host_explanation_mentions_image_build() {
        let text = explain_host("kernel");
        assert!(text.contains("host-packages.txt"));
        assert!(text.contains("make base"));
    }
}
