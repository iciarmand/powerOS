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

## Remaining

- [ ] Build the base image with the Rust tools (`make base`) and check every binary in it
- [ ] Build the desktop image with the Rust launcher (`make desktop`)
- [ ] Run the aarch64 code path of `powercpu` and `asm/cpu_aarch64.S` on an aarch64 host (not tested yet)
- [ ] Start a real GNOME session on a host with Wayland, GPU and audio
- [ ] Test GPU and audio forwarding on real hardware
- [ ] Check the first CI image job run on GitHub
- [ ] Bare-metal installer and VM image release
- [ ] Decide if `vm/run-vm.sh` stays in Bash (it is a helper script, not OS code)
