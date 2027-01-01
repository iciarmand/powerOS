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
- [x] Installer plan in `docs/installer.md` and image build script `scripts/build-image.sh` (`make iso`, `make qcow2`)
- [x] Installer ISO built from `localhost/poweros/base:latest` with `bootc-image-builder` in Docker: `out/poweros-install.iso`, 2.1 GB, ISO 9660 bootable (BIOS + UEFI), Anaconda + OCI payload in `/container`
- [x] Image builder `installer/Containerfile` (renamed `bwrap` for Ubuntu AppArmor; copies builder podman into the build tree for qcow2); script relaxes `kernel.apparmor_restrict_unprivileged_userns` during the build and restores it
- [x] qcow2 VM image built with `bootc-image-builder --type qcow2` (`out/poweros.qcow2`, 1.4 GB); booted with UEFI: Docker active, `pwr`, `powerbox`, `powercpu`, `bootc` present, `podman` absent
- [x] CI release workflow verified: manual run `52394541714` passed; tag `v0.1.0-dev` run `52400533055` built the ISO and qcow2 and published release files (`poweros-install.iso.part-00/01`, `poweros.qcow2`, `README.txt`, `SHA256SUMS`)
- [x] Booted the ISO in QEMU with UEFI (OVMF): Anaconda installed the host image to a qcow2 disk and reported `Install finished`
- [x] First boot of the installed disk: Docker 29.10.2 active, `pwr status`, `powerbox`, `powercpu`, `bootc status` and `docker info` run; `podman` command is absent
- [x] Clean second boot of the installed disk: `docker.service` starts again
- [x] Live `bootc` and `docker` backends checked on the installed VM (the image has no `flatpak` or `snap`)
- [x] ISO label `powerOS-0.1-Installer` (`installer/config.toml`), boot menu text `Install powerOS 10` and version `powerOS 0.1` (`base/os-release`); installed system reports `powerOS` in `/etc/os-release`; branded ISO installed in QEMU with UEFI and reached `Install finished`
- [x] Secure Boot and disk encryption (LUKS) notes in `docs/installer.md`
- [x] Branded release files published: tag `v0.1.0-dev` moved to `8465e4e`; run `52412981713` rebuilt the ISO and qcow2 from the branded host image and replaced the release files (`poweros-install.iso.part-00/01`, `poweros.qcow2`, `README.txt`, `SHA256SUMS`). Joined release ISO: checksum matches `SHA256SUMS`, volume ID `powerOS-0.1-Installer`, menu `Install powerOS 10`; booted in QEMU with UEFI and reached `Install finished` (QEMU exit 0)
- [x] Installer kickstart fix: restore `rootpw --lock`, `lang`, `keyboard`, `timezone` and `network` in `installer/config.toml` so the install runs without user input; rebuilt ISO installs unattended on PVSCSI (UEFI) and SATA (BIOS) disks and the installed system boots
- [x] Installer ISO boot menu loads storage drivers early (`rd.driver.pre`) so VMware PVSCSI and other disks are found even when device enumeration is late
- [x] Installer lets the user create an account and set the root password: the kickstart no longer sets `rootpw`, so Anaconda stops at the summary instead of auto-installing
- [x] Default administrator account `power` (password `power`, wheel group) in the host image for console login on the qcow2 image and as a fallback
- [x] `vm/run-vm.sh` uses `virtio-vga` and `gtk` without OpenGL by default; `POWEROS_DISPLAY` and `POWEROS_VGA` can override it (`virtio-vga-gl`/`gtk,gl=on` for virgl)
- [x] Host image has a display manager: `@GNOME`, `ptyxis` and `firefox` in `base/packages.txt`; `graphical.target` is the default and `gdm.service` is enabled. A qcow2 built from the image boots in QEMU to the GDM login screen and lists the `power` user
- [x] Rust branding tool `powerbrand` rewrites `os-release`, release and issue files to powerOS (`ID="poweros"`, `PRETTY_NAME="powerOS 0.1"`) and replaces remaining CentOS/Fedora logos and wallpapers; initramfs is rebuilt so the boot/initrd identity is powerOS too
- [x] Login screen fixes: the date/time stays visible and uses a plain `:` (the installed fonts lack the Unicode ratio separator GNOME uses), and typed passwords show `*`

## Remaining

- [ ] Start a real GNOME session on a host with Wayland, GPU and audio
- [ ] Test GPU and audio forwarding on real hardware
- [ ] Check the `flatpak` and `snap` backends of `pwr` on a host that has them
- [ ] Test the ISO on real hardware
- [ ] Installer UI in Rust (no Bash logic)
- [ ] Add LUKS disk encryption to the installer flow
