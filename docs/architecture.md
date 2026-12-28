# powerOS architecture

powerOS has three layers. Each layer has one owner and one package model.

| Layer | Owner | Package model | Directory |
|---|---|---|---|
| 1. Host image | CentOS Stream 10 / RHEL-compatible `bootc` | RPM, baked into the image | `base/` |
| 2. Experience | Ubuntu 26.04 containers | APT, Snap, Flatpak | `ubuntu/`, `desktop/` |
| 3. Interface | `pwr` CLI and `powerbox` | Routes to the right backend | `cli/`, `powerbox/` |

## Languages

All user-space code is written in Rust. Assembly stays for low-level CPU tasks.

| Component | Language | Source | Build |
|---|---|---|---|
| `pwr` CLI | Rust | `cli/src/` | `cargo build --release` |
| `powerbox` | Rust | `powerbox/src/` | `cargo build --release` |
| `power-desktop` launcher | Rust | `desktop/src/main.rs` | `cargo build --release` |
| `powercpu` CPU report | Rust + Assembly | `powercpu/src/`, `asm/` | `cargo build --release` |

`powercpu` prints the CPU architecture and features. The Rust front end calls
two Assembly routines. The x86_64 file (`asm/cpu_x86_64.S`) uses `cpuid`.
The aarch64 file (`asm/cpu_aarch64.S`) reads `ID_AA64PFR0_EL1` and
`ID_AA64ISAR0_EL1`. `powercpu/build.rs` assembles the file for the target
architecture and links it into the binary. `make cross-aarch64` cross-builds
`powercpu` and runs its tests under `qemu-aarch64`.

## Why two package models do not mix

The host uses `/var/lib/rpm` and DNF repos. Containers use `/var/lib/dpkg`
and APT repos. They never share a root filesystem. This removes file
ownership conflicts and dependency solver clashes.

## Routing rules

| Request | Backend | Command |
|---|---|---|
| System package (kernel, driver, security) | Host image | `bootc upgrade` |
| User application | Flatpak or Snap | `flatpak install` / `snap install` |
| Development dependency | Ubuntu 26.04 container | `powerbox enter` + `apt install` |
| Enterprise RPM | Host image build | `pwr install --host <rpm>` then `make base` |

## Container runtime

Docker Engine is the default. `containerd` + `nerdctl` is the alternative.
The `podman` command is removed from the base image; the `podman` package
stays only because the `bootc` package depends on it. The installer ISO is
built from the host image with `bootc-image-builder` (see `docs/installer.md`).

## Image names

| Image | Tag | Built from |
|---|---|---|
| `localhost/poweros/base` | `latest` | `base/Containerfile` |
| `localhost/poweros/ubuntu` | `26.04` | `ubuntu/Containerfile` |
| `localhost/poweros/desktop` | `latest` | `desktop/Containerfile` |
