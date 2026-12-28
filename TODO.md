# powerOS TODO

Goal: write all user-space OS code in Rust. Keep Assembly for low-level tasks.
Shell and build files stay as they are.

## Done

- [x] `pwr` CLI in Rust — `cli/`
- [x] `powerbox` container tool in Rust — `powerbox/` (was C)
- [x] `power-desktop-session` launcher in Rust — `desktop/` (was C++20)
- [x] `powercpu` front end in Rust — `powercpu/` (was C)
- [x] Keep Assembly for low-level CPU detection: `asm/cpu_x86_64.S` and `asm/cpu_aarch64.S`
- [x] Remove all C and C++ sources (`asm/main.c`, `powerbox/*.c`, `desktop/src/session.cpp`)
- [x] Unit tests for every Rust crate; `make check` runs all tests
- [x] Container files build every tool from Rust source, with Assembly for `powercpu`
- [x] CI tests and builds all Rust crates
- [x] README, architecture, roadmap and contributing docs describe the new layout
- [x] `make base` builds the host image; `pwr`, `powerbox` and `powercpu` run in it, Podman is removed, Docker Engine is present
- [x] `make ubuntu` builds the Ubuntu 26.04 dev image
- [x] `make desktop` builds the desktop image; the Rust launcher runs inside it (added missing `sudo` package)
- [x] Keep `vm/run-vm.sh` in Bash: it is a helper script, not OS code
- [x] `scripts/check-images.sh` builds the images and checks the tools inside them; CI image job runs it
- [x] aarch64 path: `asm/cpu_aarch64.S` assembles for aarch64, `powercpu` builds and its tests pass under `qemu-aarch64` (`make cross-aarch64`)
- [x] First CI image job run on GitHub: run `52375015891` passed

- [x] Host image includes `bootc` (needed by the installer and by `bootc upgrade`); `podman` command stays removed
- [x] Installer plan in `docs/installer.md` and ISO build script `scripts/build-iso.sh` (`make iso`, `out/poweros-install.iso`)
- [x] Installer ISO built from `localhost/poweros/base:latest` with `bootc-image-builder` in Docker: `out/poweros-install.iso`, 2.1 GB, ISO 9660 bootable (BIOS + UEFI), Anaconda + OCI payload in `/container`
- [x] ISO builder image `installer/Containerfile` (renamed `bwrap` for Ubuntu AppArmor); script relaxes `kernel.apparmor_restrict_unprivileged_userns` during the build and restores it
- [x] Booted the ISO in QEMU with UEFI (OVMF): Anaconda installed the host image to a qcow2 disk and reported `Install finished`
- [x] First boot of the installed disk: Docker 29.10.2 active, `pwr status`, `powerbox`, `powercpu`, `bootc status` and `docker info` run; `podman` command is absent
- [x] Clean second boot of the installed disk: `docker.service` starts again
- [x] Live `bootc` and `docker` backends checked on the installed VM (the image has no `flatpak` or `snap`)

## Remaining

- [ ] Start a real GNOME session on a host with Wayland, GPU and audio
- [ ] Test GPU and audio forwarding on real hardware
- [ ] Check the `flatpak` and `snap` backends of `pwr` on a host that has them
- [ ] Test the ISO on real hardware
- [ ] Build the ISO and a `qcow2` VM image in CI and publish them as release files
- [ ] Installer UI in Rust (no Bash logic)
