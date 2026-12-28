//! Host package list for `pwr install --host`.
//!
//! The host rootfs is immutable, so host RPMs cannot be installed at runtime.
//! `pwr` records them in /var/lib/poweros/host-packages.txt. `make base` reads
//! this list and bakes the packages into the host image.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

const DEFAULT_STATE_DIR: &str = "/var/lib/poweros";
const FILE_NAME: &str = "host-packages.txt";

pub fn state_file() -> PathBuf {
    let dir = env::var_os("PWR_STATE_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_STATE_DIR));
    dir.join(FILE_NAME)
}

fn normalize(package: &str) -> Result<String, String> {
    let name = package.trim().to_lowercase();
    if name.is_empty() {
        return Err("package name is empty".to_string());
    }
    if name.starts_with('-')
        || name
            .chars()
            .any(|c| c.is_whitespace() || c == '/' || c == '\\')
    {
        return Err(format!("invalid package name: {package}"));
    }
    Ok(name)
}

/// Return the recorded host packages.
pub fn list() -> Vec<String> {
    match fs::read_to_string(state_file()) {
        Ok(text) => text
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(str::to_string)
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Add a package. Returns Ok(true) when it was added, Ok(false) when present.
pub fn add(package: &str) -> Result<bool, String> {
    let name = normalize(package)?;
    let path = state_file();
    if list().contains(&name) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    writeln!(file, "{name}").map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(true)
}

/// Remove a package. Returns Ok(true) when it was removed, Ok(false) when absent.
pub fn remove(package: &str) -> Result<bool, String> {
    let name = normalize(package)?;
    let existing = list();
    if !existing.contains(&name) {
        return Ok(false);
    }
    let kept: Vec<String> = existing.into_iter().filter(|p| p != &name).collect();
    let path = state_file();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    let body = if kept.is_empty() {
        String::new()
    } else {
        format!("{}\n", kept.join("\n"))
    };
    fs::write(&path, body).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(true)
}
