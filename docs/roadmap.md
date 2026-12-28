# powerOS roadmap

| Phase | Timeline | Deliverables | Status |
|---|---|---|---|
| Phase 1 | 6 months | CentOS Stream 10 `bootc` base with Docker/containerd; `powerbox`; GNOME 50 container session prototype | In progress |
| Phase 2 | 12 months | `pwr` CLI with routing; Snap/Flatpak integration; VM images | Started (routing core) |
| Phase 3 | 18 months | Developer preview release; bare-metal installer; documentation | Planned |

## Now

- [x] Project scaffold and build targets
- [x] Tools in Assembly, C, C++ and Rust: `pwr` (Rust), `powerbox` (C), `power-desktop` (C++), `powercpu` (Assembly + C)
- [x] `powerbox` implementation on Docker/containerd
- [x] `pwr` CLI routing core with dry-run and backend detection
- [x] `base/` Containerfile (CentOS Stream 10, Docker Engine, Podman removed)
- [x] `ubuntu/` dev toolchain container
- [x] `desktop/` GNOME 50 container prototype
- [ ] CI image builds on pull requests
- [ ] GPU and audio forwarding test on real hardware
- [x] `pwr upgrade` for host image + flatpaks + snaps + container images
- [x] C unit test for `powerbox` container names
- [x] `pwr install --host` records host packages; `make base` bakes them into the image
- [x] `pwr host list|add|remove` and end-to-end CLI tests
- [ ] Bare-metal installer and VM image release
