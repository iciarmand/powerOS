//! Routing rules for pwr.
//!
//! One package request maps to one backend:
//!
//!   host    -> the immutable host image (bootc). Kernel, drivers, security.
//!   ubuntu  -> the Ubuntu 26.04 dev container (apt inside).
//!   flatpak -> user applications from Flathub.
//!   snap    -> user applications from the Snap store.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Host,
    Ubuntu,
    Flatpak,
    Snap,
}

impl Backend {
    pub fn from_flag(flag: &str) -> Option<Backend> {
        match flag {
            "host" => Some(Backend::Host),
            "ubuntu" | "dev" => Some(Backend::Ubuntu),
            "flatpak" => Some(Backend::Flatpak),
            "snap" => Some(Backend::Snap),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Backend::Host => "host",
            Backend::Ubuntu => "ubuntu",
            Backend::Flatpak => "flatpak",
            Backend::Snap => "snap",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub backend: Backend,
    pub package: String,
    pub reason: String,
}

// System packages live in the host image. APT and DNF never share a rootfs.
const SYSTEM_PACKAGES: &[&str] = &[
    "kernel", "kernel-core", "kernel-devel", "kernel-headers", "linux",
    "linux-firmware", "firmware", "microcode", "intel-microcode", "amd-ucode",
    "systemd", "bootc", "selinux-policy", "selinux-policy-targeted",
    "crypto-policies", "openssh-server", "openssh-clients", "docker-ce",
    "docker-ce-cli", "containerd.io", "docker-buildx-plugin",
    "docker-compose-plugin", "linux-firmware-nvidia", "nvidia-driver",
    "mesa-vulkan-drivers", "pipewire", "wireplumber", "firewalld",
];

// Development dependencies go into the Ubuntu container.
const DEV_PACKAGES: &[&str] = &[
    "gcc", "g++", "clang", "llvm", "make", "cmake", "ninja-build", "ninja",
    "pkg-config", "autoconf", "automake", "python3", "python3-pip",
    "python3-venv", "nodejs", "npm", "yarn", "go", "golang", "rustc",
    "cargo", "javac", "openjdk", "openjdk-21-jdk", "git", "curl", "wget",
    "vim", "neovim", "tmux", "gdb", "valgrind", "libssl-dev", "libpq-dev",
    "build-essential", "sqlite3", "postgresql-client", "docker-compose",
];

// User-facing applications. Default to Flatpak; --snap overrides.
const APP_PACKAGES: &[&str] = &[
    "firefox", "chromium", "google-chrome", "brave", "vivaldi", "spotify",
    "slack", "discord", "code", "vscode", "vscodium", "vlc", "gimp",
    "inkscape", "blender", "libreoffice", "thunderbird", "obsidian",
    "telegram", "signal", "obs-studio", "krita", "okular", "zed",
    "gnome-calculator", "gnome-text-editor", "handbrake", "steam",
];

/// Pick a backend for a package name.
pub fn classify(package: &str) -> Result<Route, String> {
    let name = package.trim().to_lowercase();
    if name.is_empty() {
        return Err("package name is empty".to_string());
    }

    if SYSTEM_PACKAGES.contains(&name.as_str()) {
        return Ok(Route {
            backend: Backend::Host,
            package: name,
            reason: "system package: host image".to_string(),
        });
    }
    if DEV_PACKAGES.contains(&name.as_str()) {
        return Ok(Route {
            backend: Backend::Ubuntu,
            package: name,
            reason: "development package: Ubuntu container".to_string(),
        });
    }
    if APP_PACKAGES.contains(&name.as_str()) {
        return Ok(Route {
            backend: Backend::Flatpak,
            package: name,
            reason: "application: Flatpak".to_string(),
        });
    }
    Ok(Route {
        backend: Backend::Flatpak,
        package: name,
        reason: "unknown package: default to Flatpak".to_string(),
    })
}

/// Route a package, with an explicit backend override.
pub fn route(package: &str, override_flag: Option<&str>) -> Result<Route, String> {
    if let Some(flag) = override_flag {
        let backend =
            Backend::from_flag(flag).ok_or_else(|| format!("unknown backend: {flag}"))?;
        return Ok(Route {
            backend,
            package: package.trim().to_lowercase(),
            reason: format!("forced backend: {}", backend.as_str()),
        });
    }
    classify(package)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_goes_to_flatpak() {
        let r = classify("firefox").unwrap();
        assert_eq!(r.backend, Backend::Flatpak);
    }

    #[test]
    fn dev_goes_to_ubuntu() {
        let r = classify("gcc").unwrap();
        assert_eq!(r.backend, Backend::Ubuntu);
    }

    #[test]
    fn system_goes_to_host() {
        let r = classify("kernel").unwrap();
        assert_eq!(r.backend, Backend::Host);
        assert_eq!(classify("docker-ce").unwrap().backend, Backend::Host);
    }

    #[test]
    fn unknown_defaults_to_flatpak() {
        let r = classify("some-new-app").unwrap();
        assert_eq!(r.backend, Backend::Flatpak);
        assert!(r.reason.contains("unknown"));
    }

    #[test]
    fn case_and_space_are_normalized() {
        let r = classify("  Firefox ").unwrap();
        assert_eq!(r.package, "firefox");
        assert_eq!(r.backend, Backend::Flatpak);
    }

    #[test]
    fn empty_name_is_rejected() {
        assert!(classify("   ").is_err());
    }

    #[test]
    fn snap_override() {
        let r = route("firefox", Some("snap")).unwrap();
        assert_eq!(r.backend, Backend::Snap);
    }

    #[test]
    fn ubuntu_override_on_app() {
        let r = route("firefox", Some("ubuntu")).unwrap();
        assert_eq!(r.backend, Backend::Ubuntu);
    }

    #[test]
    fn bad_override() {
        assert!(route("firefox", Some("podman")).is_err());
    }
}
