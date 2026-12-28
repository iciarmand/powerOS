"""Routing rules for pwr.

One package request maps to one backend:

  host    -> the immutable host image (bootc). Kernel, drivers, security.
  ubuntu  -> the Ubuntu 26.04 dev container (apt inside).
  flatpak -> user applications from Flathub.
  snap    -> user applications from the Snap store.
"""

from dataclasses import dataclass

HOST = "host"
UBUNTU = "ubuntu"
FLATPAK = "flatpak"
SNAP = "snap"

BACKENDS = (HOST, UBUNTU, FLATPAK, SNAP)

# System packages live in the host image. APT and DNF never share a rootfs.
SYSTEM_PACKAGES = {
    "kernel", "kernel-core", "kernel-devel", "kernel-headers", "linux",
    "linux-firmware", "firmware", "microcode", "intel-microcode", "amd-ucode",
    "systemd", "bootc", "selinux-policy", "selinux-policy-targeted",
    "crypto-policies", "openssh-server", "openssh-clients", "docker-ce",
    "docker-ce-cli", "containerd.io", "docker-buildx-plugin",
    "docker-compose-plugin", "linux-firmware-nvidia", "nvidia-driver",
    "mesa-vulkan-drivers", "pipewire", "wireplumber", "firewalld",
}

# Development dependencies go into the Ubuntu container.
DEV_PACKAGES = {
    "gcc", "g++", "clang", "llvm", "make", "cmake", "ninja-build", "ninja",
    "pkg-config", "autoconf", "automake", "python3", "python3-pip",
    "python3-venv", "nodejs", "npm", "yarn", "go", "golang", "rustc",
    "cargo", "javac", "openjdk", "openjdk-21-jdk", "git", "curl", "wget",
    "vim", "neovim", "tmux", "gdb", "valgrind", "libssl-dev", "libpq-dev",
    "build-essential", "sqlite3", "postgresql-client", "docker-compose",
}

# User-facing applications. Default to Flatpak; --snap overrides.
APP_PACKAGES = {
    "firefox", "chromium", "google-chrome", "brave", "vivaldi", "spotify",
    "slack", "discord", "code", "vscode", "vscodium", "vlc", "gimp",
    "inkscape", "blender", "libreoffice", "thunderbird", "obsidian",
    "telegram", "signal", "obs-studio", "krita", "okular", "zed",
    "gnome-calculator", "gnome-text-editor", "handbrake", "steam",
}


@dataclass(frozen=True)
class Route:
    backend: str
    package: str
    reason: str


def classify(package: str) -> Route:
    """Pick a backend for a package name."""
    name = package.strip().lower()
    if not name:
        raise ValueError("package name is empty")

    if name in SYSTEM_PACKAGES:
        return Route(HOST, name, "system package: host image")
    if name in DEV_PACKAGES:
        return Route(UBUNTU, name, "development package: Ubuntu container")
    if name in APP_PACKAGES:
        return Route(FLATPAK, name, "application: Flatpak")
    return Route(FLATPAK, name, "unknown package: default to Flatpak")


def route(package: str, override: str | None = None) -> Route:
    """Route a package, with an explicit backend override."""
    if override is not None:
        if override not in BACKENDS:
            raise ValueError(f"unknown backend: {override}")
        return Route(override, package.strip().lower(), f"forced backend: {override}")
    return classify(package)
