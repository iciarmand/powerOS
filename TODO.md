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

- [x] Installer plan in `docs/installer.md` and first installer script `scripts/install-to-disk.sh` (dry-run and usage checks only; not run on a real disk)

## Remaining

- [ ] Start a real GNOME session on a host with Wayland, GPU and audio
- [ ] Test GPU and audio forwarding on real hardware
- [ ] Check the live `pwr` backends on a running powerOS host (`bootc`, `flatpak`, `snap`, `docker`)
- [ ] Run the installer on a real disk or QEMU disk and check the first boot
- [ ] VM image build script and release (`docs/installer.md`, step 2)
- [ ] Installer image and installer UI in Rust (`docs/installer.md`, steps 3 and 4)
- [ ] Release the bare-metal installer
