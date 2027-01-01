//! powerbrand: rewrite the CentOS identity files and leftover CentOS/Fedora
//! artwork to powerOS.
//!
//! Usage: powerbrand apply [--root DIR]
//!        powerbrand version | help

use std::env;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process;

pub const OS_RELEASE: &str = "\
NAME=\"powerOS\"
VERSION=\"0.1\"
RELEASE_TYPE=stable
ID=\"poweros\"
ID_LIKE=\"centos rhel fedora\"
VERSION_ID=\"10\"
PLATFORM_ID=\"platform:el10\"
PRETTY_NAME=\"powerOS 0.1\"
ANSI_COLOR=\"0;36\"
LOGO=\"poweros-logo\"
CPE_NAME=\"cpe:/o:poweros:poweros:10\"
HOME_URL=\"https://github.com/iciarmand/powerOS\"
VENDOR_NAME=\"powerOS\"
VENDOR_URL=\"https://github.com/iciarmand/powerOS\"
BUG_REPORT_URL=\"https://github.com/iciarmand/powerOS/issues\"
";

pub const RELEASE: &str = "powerOS release 0.1 (RHEL 10 compatible)\n";

pub const ISSUE: &str = "\
Welcome to powerOS 0.1

Kernel \\r on \\m
";

const HELP: &str = "\
Usage: powerbrand apply [--root DIR]
       powerbrand version | help

Rewrites /usr/lib/os-release, release and issue files, and leftover
CentOS/Fedora logo and wallpaper files to powerOS.
";

fn write_file(root: &Path, rel: &str, data: &[u8]) -> io::Result<()> {
    let path = root.join(rel.trim_start_matches('/'));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, data)?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644))?;
    Ok(())
}

/// Copy a powerOS logo asset over a legacy destination, if the destination
/// already exists (or always for the core boot artifacts).
fn install_asset(root: &Path, src_rel: &str, dst_rel: &str) -> io::Result<()> {
    let src = root.join("usr/share/poweros/logo").join(src_rel);
    let dst = root.join(dst_rel.trim_start_matches('/'));
    if !src.is_file() {
        return Ok(());
    }
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(&src, &dst)?;
    fs::set_permissions(&dst, fs::Permissions::from_mode(0o644))?;
    Ok(())
}

fn remove_path(path: &Path) {
    if path.is_dir() {
        let _ = fs::remove_dir_all(path);
    } else {
        let _ = fs::remove_file(path);
    }
}

fn apply(root: &Path) -> io::Result<()> {
    // Identity files: systemd, BLS boot entries, getty and tools read these.
    write_file(root, "/usr/lib/os-release", OS_RELEASE.as_bytes())?;
    write_file(root, "/etc/poweros-release", RELEASE.as_bytes())?;
    // Keep the old file name for tools that expect it, but with powerOS text.
    write_file(root, "/etc/centos-release", RELEASE.as_bytes())?;
    write_file(root, "/etc/issue", ISSUE.as_bytes())?;
    write_file(root, "/etc/issue.net", "Welcome to powerOS 0.1\n".as_bytes())?;

    // Core boot, login and installer logos and icons.
    let logo_pairs = [
        ("poweros-logo.png", "/usr/share/pixmaps/fedora-logo.png"),
        ("fedora-logo-small.png", "/usr/share/pixmaps/fedora-logo-small.png"),
        ("poweros-gdm-logo.png", "/usr/share/pixmaps/fedora-gdm-logo.png"),
        ("fedora-logo-sprite.png", "/usr/share/pixmaps/fedora-logo-sprite.png"),
        ("poweros-logo.svg", "/usr/share/pixmaps/fedora-logo-sprite.svg"),
        ("fedora-logo.ico", "/usr/share/pixmaps/fedora-logo.ico"),
        ("system-logo-white.png", "/usr/share/pixmaps/system-logo-white.png"),
        ("bootlogo_128.png", "/usr/share/pixmaps/bootloader/bootlogo_128.png"),
        ("bootlogo_256.png", "/usr/share/pixmaps/bootloader/bootlogo_256.png"),
        ("poweros-logo.svg", "/usr/share/centos-logos/fedora_logo.svg"),
        (
            "poweros-logo.svg",
            "/usr/share/centos-logos/fedora_logo_darkbackground.svg",
        ),
        (
            "poweros-logo.svg",
            "/usr/share/centos-logos/fedora_logo_lightbackground.svg",
        ),
        (
            "poweros-logo.svg",
            "/usr/share/icons/hicolor/scalable/apps/org.fedoraproject.AnacondaInstaller.svg",
        ),
        (
            "poweros-logo.svg",
            "/usr/share/doc/HTML/common/img/centos-logo.svg",
        ),
        (
            "poweros-logo-256.png",
            "/usr/share/doc/HTML/common/img/centos-motif.png",
        ),
    ];
    for (src, dst) in logo_pairs {
        install_asset(root, src, dst)?;
    }

    // Remove CentOS wallpapers and the CentOS wallpaper entry.
    for rel in [
        "/usr/share/backgrounds/centos-day.png",
        "/usr/share/backgrounds/centos-night.png",
        "/usr/share/backgrounds/centos.xml",
        "/usr/share/wallpapers/CentOS_Default",
    ] {
        remove_path(&root.join(rel.trim_start_matches('/')));
    }

    Ok(())
}

fn run(args: &[String]) -> i32 {
    let mut root = PathBuf::from("/");
    match args.first().map(String::as_str) {
        Some("help") | Some("-h") | Some("--help") | None => {
            print!("{HELP}");
            0
        }
        Some("version") | Some("--version") => {
            println!("powerbrand {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("apply") => {
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--root" => {
                        if i + 1 >= args.len() {
                            eprintln!("powerbrand: --root needs a directory");
                            return 2;
                        }
                        root = PathBuf::from(&args[i + 1]);
                        i += 2;
                    }
                    other => {
                        eprintln!("powerbrand: unknown option: {other}");
                        return 2;
                    }
                }
            }
            match apply(&root) {
                Ok(()) => {
                    println!("powerbrand: applied powerOS branding to {}", root.display());
                    0
                }
                Err(err) => {
                    eprintln!("powerbrand: {err}");
                    1
                }
            }
        }
        Some(other) => {
            eprintln!("powerbrand: unknown command: {other}");
            eprintln!("Run 'powerbrand help'.");
            2
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    process::exit(run(&args));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!(
            "powerbrand-test-{name}-{}",
            process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn read(root: &Path, rel: &str) -> String {
        fs::read_to_string(root.join(rel.trim_start_matches('/'))).unwrap()
    }

    #[test]
    fn os_release_is_poweros_and_has_no_centos() {
        assert!(OS_RELEASE.contains("NAME=\"powerOS\""));
        assert!(OS_RELEASE.contains("ID=\"poweros\""));
        assert!(OS_RELEASE.contains("PRETTY_NAME=\"powerOS 0.1\""));
        assert!(OS_RELEASE.contains("VERSION_ID=\"10\""));
        // ID_LIKE names centos so image builders pick the CentOS Stream 10
        // distro definitions. No other line names CentOS.
        assert!(OS_RELEASE.contains("ID_LIKE=\"centos rhel fedora\""));
        let without_id_like: String = OS_RELEASE
            .lines()
            .filter(|l| !l.starts_with("ID_LIKE="))
            .collect::<Vec<_>>()
            .join("\n")
            .to_lowercase();
        assert!(!without_id_like.contains("centos"));
    }

    #[test]
    fn apply_writes_identity_files() {
        let root = temp_root("identity");
        apply(&root).unwrap();
        assert_eq!(read(&root, "usr/lib/os-release"), OS_RELEASE);
        assert!(read(&root, "etc/poweros-release").contains("powerOS release 0.1"));
        let legacy = read(&root, "etc/centos-release");
        assert!(legacy.contains("powerOS release 0.1"));
        assert!(!legacy.to_lowercase().contains("centos"));
        let issue = read(&root, "etc/issue");
        assert!(issue.contains("Welcome to powerOS 0.1"));
        assert!(!issue.to_lowercase().contains("centos"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn apply_replaces_legacy_artwork_and_removes_centos_wallpapers() {
        let root = temp_root("art");
        let logo_dir = root.join("usr/share/poweros/logo");
        fs::create_dir_all(&logo_dir).unwrap();
        fs::write(logo_dir.join("poweros-logo.svg"), b"<svg>powerOS</svg>").unwrap();
        fs::write(logo_dir.join("poweros-logo-256.png"), b"png").unwrap();
        fs::write(logo_dir.join("poweros-logo.png"), b"png").unwrap();
        fs::write(logo_dir.join("poweros-gdm-logo.png"), b"gdm").unwrap();
        fs::write(logo_dir.join("bootlogo_128.png"), b"boot128").unwrap();
        fs::create_dir_all(root.join("usr/share/pixmaps/bootloader")).unwrap();
        fs::write(root.join("usr/share/pixmaps/bootloader/bootlogo_128.png"), b"old").unwrap();
        fs::create_dir_all(root.join("usr/share/wallpapers/CentOS_Default")).unwrap();
        fs::write(root.join("usr/share/wallpapers/CentOS_Default/metadata.json"), b"old").unwrap();
        fs::create_dir_all(root.join("usr/share/backgrounds")).unwrap();
        fs::write(root.join("usr/share/backgrounds/centos-day.png"), b"old").unwrap();

        apply(&root).unwrap();
        assert_eq!(
            read(&root, "usr/share/pixmaps/bootloader/bootlogo_128.png"),
            "boot128"
        );
        assert_eq!(
            read(&root, "usr/share/pixmaps/fedora-gdm-logo.png"),
            "gdm"
        );
        assert!(!root.join("usr/share/wallpapers/CentOS_Default").exists());
        assert!(!root.join("usr/share/backgrounds/centos-day.png").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn cli_help_version_and_errors() {
        assert_eq!(run(&["--help".to_string()]), 0);
        assert_eq!(run(&["version".to_string()]), 0);
        assert_eq!(run(&["bogus".to_string()]), 2);
        assert_eq!(run(&["apply".to_string(), "--root".to_string()]), 2);
    }
}
