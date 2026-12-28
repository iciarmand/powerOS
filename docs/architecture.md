# powerOS architecture

powerOS has three layers. Each layer has one owner and one package model.

| Layer | Owner | Package model | Directory |
|---|---|---|---|
| 1. Host image | CentOS Stream 10 / RHEL-compatible `bootc` | RPM, baked into the image | `base/` |
| 2. Experience | Ubuntu 26.04 containers | APT, Snap, Flatpak | `ubuntu/`, `desktop/` |
| 3. Interface | `pwr` CLI and `powerbox` | Routes to the right backend | `cli/`, `powerbox/` |

## Languages

powerOS uses Assembly, C, C++ and Rust.

| Component | Language | Source | Build |
|---|---|---|---|
| `pwr` CLI | Rust | `cli/src/` | `cargo build --release` |
| `powerbox` | C | `powerbox/src/powerbox.c` | `make powerbox` |
| `power-desktop` launcher | C++20 | `desktop/src/session.cpp` | `make desktop-bin` |
| `powercpu` CPU report | Assembly + C | `asm/` | `make powercpu` |

`powercpu` prints the CPU architecture and features. The x86_64 file uses
`cpuid`. The aarch64 file reads `ID_AA64PFR0_EL1` and `ID_AA64ISAR0_EL1`.
The image build picks the Assembly file for the host architecture.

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
| Enterprise RPM | Host image build | `pwr install --host <rpm>` (planned) |

## Container runtime

Docker Engine is the default. `containerd` + `nerdctl` is the alternative.
Podman is removed from the base image.

## Image names

| Image | Tag | Built from |
|---|---|---|
| `localhost/poweros/base` | `latest` | `base/Containerfile` |
| `localhost/poweros/ubuntu` | `26.04` | `ubuntu/Containerfile` |
| `localhost/poweros/desktop` | `latest` | `desktop/Containerfile` |
