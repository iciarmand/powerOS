//! power-desktop session launcher.
//! Starts the containerized GNOME session on the host Wayland display.
//! The host passes the Wayland socket, the GPU devices and the audio socket.

use std::env;
use std::fs;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::process::CommandExt;
use std::process::Command;

const DEFAULT_SESSION: &str = "ubuntu";

const USAGE: &str = "\
Usage: power-desktop-session [--check | --help]

Starts gnome-session inside the power-desktop container on the host
Wayland socket. Environment:
  XDG_RUNTIME_DIR           runtime directory (default /run/user/<uid>)
  WAYLAND_DISPLAY           Wayland socket name (default wayland-0)
  POWER_DESKTOP_SESSION     GNOME session name (default ubuntu)

Options:
  --check   verify the Wayland socket and exit
  --help    show this help
";

extern "C" {
    fn getuid() -> u32;
}

fn env_or(name: &str, fallback: &str) -> String {
    match env::var(name) {
        Ok(value) if !value.is_empty() => value,
        _ => fallback.to_string(),
    }
}

/// Check that runtime_dir/display is a socket.
fn check_wayland(runtime_dir: &str, display: &str) -> Result<(), String> {
    let path = format!("{runtime_dir}/{display}");
    let meta = fs::symlink_metadata(&path)
        .map_err(|_| format!("power-desktop: no Wayland socket at {path}"))?;
    if !meta.file_type().is_socket() {
        return Err(format!("power-desktop: {path} is not a socket"));
    }
    Ok(())
}

fn run(args: &[String]) -> i32 {
    let mut check_only = false;
    for arg in args {
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{USAGE}");
                return 0;
            }
            "--check" => check_only = true,
            other => {
                eprintln!("power-desktop: unknown option: {other}");
                eprint!("{USAGE}");
                return 2;
            }
        }
    }

    let default_runtime = format!("/run/user/{}", unsafe { getuid() });
    let runtime_dir = env_or("XDG_RUNTIME_DIR", &default_runtime);
    let display = env_or("WAYLAND_DISPLAY", "wayland-0");
    let session = env_or("POWER_DESKTOP_SESSION", DEFAULT_SESSION);

    if let Err(err) = check_wayland(&runtime_dir, &display) {
        eprintln!("{err}");
        return 1;
    }

    if check_only {
        println!("power-desktop: Wayland socket ok at {runtime_dir}/{display}");
        return 0;
    }

    env::set_var("XDG_RUNTIME_DIR", &runtime_dir);
    env::set_var("WAYLAND_DISPLAY", &display);
    env::set_var("XDG_SESSION_TYPE", "wayland");
    env::set_var("XDG_CURRENT_DESKTOP", "GNOME");

    let session_arg = format!("--session={session}");
    let err = Command::new("dbus-run-session")
        .arg("--")
        .arg("gnome-session")
        .arg(&session_arg)
        .exec();
    eprintln!("power-desktop: exec: {err}");
    127
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    std::process::exit(run(&args));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir = env::temp_dir().join(format!("power-desktop-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn missing_socket_is_reported() {
        let err = check_wayland("/nonexistent-poweros-runtime", "wayland-0").unwrap_err();
        assert!(err.contains("no Wayland socket at /nonexistent-poweros-runtime/wayland-0"));
    }

    #[test]
    fn real_socket_passes() {
        let dir = temp_dir("socket");
        let _listener = UnixListener::bind(dir.join("wayland-0")).unwrap();
        assert!(check_wayland(dir.to_str().unwrap(), "wayland-0").is_ok());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn regular_file_is_not_a_socket() {
        let dir = temp_dir("file");
        fs::write(dir.join("wayland-0"), b"x").unwrap();
        let err = check_wayland(dir.to_str().unwrap(), "wayland-0").unwrap_err();
        assert!(err.contains("is not a socket"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn help_and_unknown_option() {
        assert_eq!(run(&["--help".to_string()]), 0);
        assert_eq!(run(&["-h".to_string()]), 0);
        assert_eq!(run(&["--bogus".to_string()]), 2);
    }
}
