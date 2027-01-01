# powerOS

> **RHEL 10 immutable base · Ubuntu 26.04 containerized experience · Docker/containerd runtime**
> A hybrid operating system that takes RHEL's stability and lifecycle as the foundation, and Ubuntu's desktop and development ecosystem as the upper-layer experience.

---

## 1. What is powerOS?

powerOS is an experimental hybrid distribution. It does **not** run APT and DNF side by side on the same root filesystem (that path leads to dependency hell). Instead, it uses a **three-layer architecture**:

```
┌─────────────────────────────────────────────────────────┐
│  Layer 3 — Unified Software Interface (`pwr` CLI)       │
│  system pkgs → bootc | apps → Snap/Flatpak | dev → containers │
├─────────────────────────────────────────────────────────┤
│  Layer 2 — Ubuntu 26.04 Experience (containerized)      │
│  GNOME 50 desktop · Snap · apt dev toolchains           │
│  Runtime: Docker / containerd (no Podman)               │
├─────────────────────────────────────────────────────────┤
│  Layer 1 — RHEL 10 Image-Mode Base (immutable)          │
│  bootc · SELinux · crypto-policies · 10-yr lifecycle    │
└─────────────────────────────────────────────────────────┘
```

**Design principles**

- **RHEL is the baseline.** Kernel, system libraries, security policy, and lifecycle all come from RHEL 10's trusted supply chain.
- **Ubuntu is the experience.** Desktop session, Snap ecosystem, and development toolchains run in containers — never on the host rootfs.
- **Docker/containerd, not Podman.** Container runtime is Docker Engine or containerd (with `nerdctl`), per project decision.
- **One package manager exposed to users.** `pwr` routes to the correct backend; users never juggle `dnf`, `apt`, `snap`, and `docker` manually.
- **Immutable by default.** The host rootfs is read-only; changes go through image updates (`bootc upgrade`) or containers.

---

## 2. Why not "APT + DNF in parallel"?

| Dimension | Ubuntu/APT | RHEL/DNF |
|---|---|---|
| Package format | `.deb` | `.rpm` |
| Database | `/var/lib/dpkg/` | `/var/lib/rpm/` |
| Repo config | `/etc/apt/sources.list` | `/etc/yum.repos.d/` |
| Dependency solver | dpkg + APT | libsolv |

Running both on one rootfs causes file-ownership conflicts, uncrossable dependency trees, and unpredictable upgrades. powerOS avoids this entirely: **deb packages live inside Ubuntu containers; rpm lives on the host; the two never share a filesystem.**

---

## 3. Architecture

### Layer 1 — RHEL 10 Image-Mode Base

- Built with `bootc` (image mode), root filesystem mounted read-only.
- End-to-end cryptographic integrity verification; tampered content is rejected by the kernel at read time.
- SELinux enforcing, system-wide crypto-policies, FIPS/compliance toolchain.
- 10-year lifecycle with predictable update cadence.

### Layer 2 — Ubuntu 26.04 Experience (containerized)

- **Desktop**: GNOME 50 session (Wayland-only, fractional scaling, HDR) running in a container with GPU passthrough and audio socket forwarding.
- **Apps**: Snap and Flatpak — cross-distribution formats, independent of deb/rpm.
- **Dev toolchains**: Ubuntu 26.04 container images, with `apt` available *inside* the container only.
- **Real-time kernel**: available as an optional host image variant (PREEMPT_RT).

### Layer 3 — Unified Software Interface

```
pwr install <pkg>          # routes automatically
pwr host list              # shows host packages queued for the next image build
pwr upgrade                # updates host image + containers + flatpaks + snaps
pwr search <term>          # queries all backends
pwr status                 # shows host image version, container health
```

Routing rules:

| Request type | Backend |
|---|---|
| Kernel, drivers, security updates | `bootc upgrade` (host image) |
| User-facing applications | Snap / Flatpak |
| Development dependencies | Ubuntu 26.04 container (apt inside) |
| Enterprise/ISV RPM software | Host image layer (via bootc build) |

> **Note**: the command is `pwr` (not `power`).

---

## 4. Container Runtime: Docker / containerd

powerOS standardizes on **Docker Engine** (default) with **containerd + `nerdctl`** as the alternative runtime. Podman is explicitly **not** used.

- Docker Engine installed from Docker's official RHEL 10 repository.
- `containerd` + `nerdctl` available as a drop-in for rootless and Kubernetes-adjacent workflows.
- Distrobox/Toolbox-style container integration is reimplemented on top of Docker/containerd (see `powerbox`, below).

> **Note**: RHEL 10 ships Podman by default; powerOS removes the `podman` command from the base image and substitutes Docker/containerd. This is a deliberate divergence from upstream RHEL. The `podman` package stays only because `bootc` depends on it.

---

## 5. Components

| Component | Purpose | Language | Status |
|---|---|---|---|
| `pwr` CLI | Unified package/update interface | Rust | Started (routing core) |
| `powerbox` | Distrobox-equivalent on Docker/containerd | Rust | Started |
| `power-desktop` | Containerized GNOME 50 session | Rust | Prototype |
| `powercpu` | Host CPU architecture and feature report | Rust + Assembly | Started |
| `powerbrand` | Host identity and logo/artwork branding | Rust | Started |
| `power-base` | RHEL 10 bootc image definition | Containerfile | In progress |
| `power-ubuntu` | Ubuntu 26.04 container images | Containerfile | In progress |
| `power-installer` | Installer ISO and VM disk image built from `power-base` with `bootc-image-builder` | `scripts/build-image.sh` | Started |

All user-space code is written in Rust, except the low-level CPU detection routines in Assembly (`asm/`). Each image builds its tools from source. See `TODO.md` for what remains.

### Repository layout

```
powerOS/
├── base/                  # power-base: CentOS Stream 10 bootc image
│   ├── Containerfile
│   └── packages.txt
├── ubuntu/                # power-ubuntu: Ubuntu 26.04 dev container
│   └── Containerfile
├── desktop/               # power-desktop: GNOME 50 container session
│   ├── Containerfile
│   ├── Cargo.toml
│   └── src/main.rs        # Rust session launcher
├── cli/                   # pwr CLI (Rust)
│   ├── Cargo.toml
│   └── src/
├── powerbox/              # powerbox container tool (Rust)
│   ├── Cargo.toml
│   └── src/
├── powerbrand/            # powerbrand identity/artwork branding (Rust)
├── powercpu/              # powercpu CPU report (Rust front end)
│   ├── Cargo.toml
│   ├── build.rs           # assembles the low-level file for the target
│   └── src/
├── asm/                   # low-level CPU detection (Assembly)
│   ├── cpu_x86_64.S
│   └── cpu_aarch64.S
├── installer/             # ISO builder Containerfile and ISO config (config.toml)
├── vm/                    # QEMU boot script
├── scripts/               # image checks and install image build script
├── docs/                  # architecture, roadmap and installer plan
├── TODO.md                # remaining work
├── Makefile
└── .github/workflows/     # CI
```

---

## 6. Getting Started (Developer Preview)

> ⚠️ powerOS is experimental. Do not use in production.

### Requirements

- x86_64 or aarch64 host with UEFI
- 8 GB RAM minimum (16 GB recommended for containerized desktop)
- GPU with Wayland-compatible drivers (for desktop session)
- For local development: Docker, Rust (cargo and rustc), a C compiler with `ar` for the Assembly files, and GNU Make

### Build the base image

```bash
git clone https://github.com/iciarmand/powerOS.git
cd powerOS
make base          # builds CentOS Stream 10 bootc image with Docker/containerd
make desktop       # builds Ubuntu 26.04 GNOME container
make all           # builds pwr, powerbox, powercpu and power-desktop-session (Rust, plus Assembly)
make check         # runs cargo tests and builds and checks every native tool
make cross-aarch64 # cross-builds and runs powercpu for aarch64 (aarch64 gcc + qemu-user)
make images-check  # builds all images and checks the tools inside them
make iso           # builds out/poweros-install.iso (installer ISO, needs Docker)
make qcow2         # builds out/poweros.qcow2 (VM disk image, needs Docker)
```

### Install to a VM (QEMU)

```bash
make vm            # boots the image in QEMU with virtio-gpu
```

### Install from the ISO

Build the installer ISO, write it to a USB stick, then boot it:

```bash
make iso                                   # writes out/poweros-install.iso
sudo dd if=out/poweros-install.iso of=/dev/sdX bs=4M status=progress oflag=sync
```

The Anaconda installer on the ISO deploys the `power-base` host image to the
chosen disk. It stops at the summary so you can create a user and set the
root password. The host image also has a default administrator account,
`power` with password `power` (change it with `passwd`), for the prebuilt
qcow2 image and as a fallback. You can also boot the ISO in QEMU. See
`docs/installer.md` for details, tests and remaining work.

### Boot the VM disk image

```bash
make qcow2                                 # writes out/poweros.qcow2
make vm                                    # boots out/poweros.qcow2 in QEMU
```

The release workflow (`.github/workflows/release.yml`) builds the ISO and the
qcow2 image and publishes them as GitHub release files on `v*` tags.

### First boot

```bash
pwr status                 # verify host image + runtime
pwr install firefox        # → Flatpak
pwr install gcc            # → Ubuntu container toolchain
powerbox enter localhost/poweros/ubuntu:26.04  # open a dev shell
```

### Try the tools without installing

```bash
make all
./build/pwr --dry-run install firefox gcc kernel
./build/pwr --dry-run install --snap firefox
./build/pwr host list
./build/pwr status
./build/powercpu                 # CPU report (Rust front end + Assembly detection)
./build/power-desktop-session --help
./build/powerbox help
```

---

## 7. Roadmap

| Phase | Timeline | Deliverables |
|---|---|---|
| **Phase 1** | 6 months | RHEL 10 bootc base with Docker/containerd; `powerbox`; GNOME 50 container session prototype |
| **Phase 2** | 12 months | `pwr` CLI with routing; Snap/Flatpak integration; VM images |
| **Phase 3** | 18 months | Developer preview release; bare-metal installer; documentation |

See `docs/roadmap.md` for the live checklist.

---

## 8. Risks & Boundaries

- **Trademarks & licensing**: "RHEL" and "Ubuntu" are trademarks of Red Hat and Canonical. powerOS does not redistribute RHEL binaries directly; the compliant path is **CentOS Stream 10** as the build source, with RHEL-compatible lifecycle tooling. Ubuntu containers are pulled from Canonical's official registry under their terms.
- **Desktop containerization latency**: Wayland-only GNOME in a container requires GPU passthrough and audio forwarding; experience will be below native install. Acceptable for developers; not yet for general desktop users.
- **Repository synchronization**: There is no automatic dependency mapping between apt and rpm; the `pwr` routing layer requires ongoing maintenance.
- **Docker licensing**: Docker Engine is Apache-2.0 (fine); Docker Desktop is not used.

---

## 9. FAQ

**Q: Can I run `dnf install` on the host?**
A: No. The host rootfs is immutable. Use `pwr install` (routes to bootc image build) or install RPMs into a container.

**Q: Can I run `apt install` on the host?**
A: No. `apt` exists only inside Ubuntu containers. Use `powerbox enter` and run it there.

**Q: Why not Podman?**
A: Project decision. Docker/containerd was chosen for ecosystem compatibility and familiar tooling. powerOS removes Podman from the RHEL base.

**Q: Is this just Fedora Silverblue + Ubuntu container?**
A: Conceptually similar, but the baseline is RHEL 10 (via CentOS Stream 10 build path) rather than Fedora, and the runtime is Docker/containerd rather than Podman. The `pwr` routing layer and `powerbox` are powerOS-specific.

**Q: Will my RHEL-certified ISV software work?**
A: RPMs can be baked into the host image layer via bootc build. Runtime installation of arbitrary RPMs on the host is intentionally not supported.

---

## 10. Contributing

See `CONTRIBUTING.md`. Areas needing help:

- `powerbox` implementation on Docker/containerd
- GNOME 50 container session (GPU/audio forwarding)
- `pwr` CLI routing logic
- CI for bootc image builds

---

## 11. License

- powerOS build scripts and tooling: **Apache-2.0**
- Base image: built from **CentOS Stream 10** sources (RHEL-compatible); RHEL binaries are not redistributed
- Ubuntu container images: pulled from Canonical's registry under Canonical's terms
- Docker Engine: Apache-2.0

---

**powerOS** — *RHEL's stability underneath, Ubuntu's ecosystem on top.*
