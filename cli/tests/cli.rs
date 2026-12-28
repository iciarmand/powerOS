//! End-to-end tests for the pwr binary.

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn pwr() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pwr"))
}

fn temp_state(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("pwr-test-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
fn help_exits_zero() {
    let out = pwr().arg("help").output().unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).contains("Usage:"));
}

#[test]
fn version_prints_version() {
    let out = pwr().arg("version").output().unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).contains("pwr 0.1.0"));
}

#[test]
fn unknown_command_exits_2() {
    let out = pwr().arg("frobnicate").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn dry_run_install_routes_packages() {
    let out = pwr()
        .args(["--dry-run", "install", "firefox", "gcc"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("firefox -> flatpak"));
    assert!(text.contains("flatpak install"));
    assert!(text.contains("gcc -> ubuntu"));
    assert!(text.contains("apt-get install -y gcc"));
}

#[test]
fn install_without_package_exits_2() {
    let out = pwr().arg("install").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn conflicting_backend_flags_exit_2() {
    let out = pwr()
        .args(["install", "--snap", "--host", "firefox"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn dry_run_host_install_does_not_write() {
    let dir = temp_state("dry-host");
    let out = pwr()
        .env("PWR_STATE_DIR", &dir)
        .args(["--dry-run", "install", "--host", "kernel"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).contains("[dry-run] add kernel"));
    assert!(!dir.join("host-packages.txt").exists());
}

#[test]
fn host_packages_round_trip() {
    let dir = temp_state("round-trip");

    let out = pwr()
        .env("PWR_STATE_DIR", &dir)
        .args(["install", "--host", "kernel", "firewalld"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).contains("recorded kernel"));

    // A duplicate add is reported, not repeated.
    let out = pwr()
        .env("PWR_STATE_DIR", &dir)
        .args(["install", "--host", "kernel"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).contains("already"));

    let file = fs::read_to_string(dir.join("host-packages.txt")).unwrap();
    assert_eq!(file.lines().collect::<Vec<_>>(), vec!["kernel", "firewalld"]);

    let out = pwr()
        .env("PWR_STATE_DIR", &dir)
        .args(["host", "list"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("kernel"));
    assert!(text.contains("firewalld"));

    let out = pwr()
        .env("PWR_STATE_DIR", &dir)
        .args(["host", "remove", "kernel"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let file = fs::read_to_string(dir.join("host-packages.txt")).unwrap();
    assert_eq!(file.lines().collect::<Vec<_>>(), vec!["firewalld"]);

    let out = pwr()
        .env("PWR_STATE_DIR", &dir)
        .args(["host", "remove", "kernel"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(stdout(&out).contains("is not in"));
}

#[test]
fn dry_run_upgrade_plan() {
    let out = pwr().args(["--dry-run", "upgrade"]).output().unwrap();
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("[dry-run] bootc upgrade"));
    assert!(text.contains("[dry-run] flatpak update -y"));
    assert!(text.contains("[dry-run] snap refresh"));
    assert!(text.contains("[dry-run] docker pull localhost/poweros/ubuntu:26.04"));
    assert!(text.contains("[dry-run] docker pull localhost/poweros/desktop:latest"));
}

#[test]
fn dry_run_upgrade_without_containers() {
    let out = pwr()
        .args(["--dry-run", "upgrade", "--no-containers"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = stdout(&out);
    assert!(text.contains("[dry-run] snap refresh"));
    assert!(!text.contains("docker pull"));
}

#[test]
fn host_add_rejects_bad_name() {
    let dir = temp_state("bad-name");
    let out = pwr()
        .env("PWR_STATE_DIR", &dir)
        .args(["host", "add", "--bad"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}
