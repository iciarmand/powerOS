# powerOS roadmap

| Phase | Timeline | Deliverables | Status |
|---|---|---|---|
| Phase 1 | 6 months | CentOS Stream 10 `bootc` base with Docker/containerd; `powerbox`; GNOME 50 container session prototype | In progress |
| Phase 2 | 12 months | `pwr` CLI with routing; Snap/Flatpak integration; VM images | Started (routing core) |
| Phase 3 | 18 months | Developer preview release; bare-metal installer; documentation | Planned |

## Now

- [x] Project scaffold and build targets
- [x] All user-space tools in Rust: `pwr`, `powerbox`, `power-desktop`, `powercpu`; Assembly kept for low-level CPU detection (`asm/`); C and C++ removed (see `TODO.md`)
- [x] `powerbox` implementation on Docker/containerd
- [x] `pwr` CLI routing core with dry-run and backend detection
- [x] `base/` Containerfile (CentOS Stream 10, Docker Engine, Podman removed)
- [x] `ubuntu/` dev toolchain container
- [x] `desktop/` GNOME 50 container prototype
- [x] `make base`, `make ubuntu` and `make desktop` image builds checked locally
- [x] Image smoke-test script `scripts/check-images.sh` (checks the tools inside all three images; used by CI)
- [x] CI image builds on GitHub: `check` and `images` jobs pass
- [ ] GPU and audio forwarding test on real hardware
- [ ] Real GNOME session start on a Wayland host
- [x] aarch64 cross-build and test of `powercpu` with `asm/cpu_aarch64.S` under `qemu-aarch64` (`make cross-aarch64`)
- [x] `pwr upgrade` for host image + flatpaks + snaps + container images
- [x] Unit tests for `powerbox` container names (Rust)
- [x] `pwr install --host` records host packages; `make base` bakes them into the image
- [x] `pwr host list|add|remove` and end-to-end CLI tests
- [x] Installer plan in `docs/installer.md` and image build script `scripts/build-image.sh` (`make iso`, `make qcow2`)
- [x] Installer ISO built from `localhost/poweros/base:latest` (`out/poweros-install.iso`, 2.1 GB, bootable BIOS + UEFI)
- [x] Boot the ISO in QEMU, complete an install and check the first boot (UEFI/OVMF, qcow2 disk, first boot checks passed)
- [x] CI release workflow `.github/workflows/release.yml` builds the ISO and the qcow2 image and publishes them as release files; verified in runs `52394541714` and `52400533055` (release `v0.1.0-dev`)
- [x] ISO label `powerOS-0.1-Installer` and boot menu `Install powerOS 10`; host image reports `powerOS 0.1` in `/usr/lib/os-release`
- [x] Secure Boot and LUKS notes in `docs/installer.md`
