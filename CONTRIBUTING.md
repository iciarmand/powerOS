# Contributing to powerOS

Thanks for your interest. powerOS is experimental. Small, focused changes are best.

## Areas that need help

- `powerbox`: container integration on Docker/containerd
- `pwr`: routing logic and backend detection
- `desktop`: GNOME session in a container (GPU and audio forwarding)
- CI for bootc image builds

## Development rules

- The host rootfs stays immutable. Do not add APT or DNF on the host.
- Use Docker or containerd. Do not use Podman.
- Keep `pwr` as the user-facing command.
- Use Assembly, C, C++ and Rust only. Each component keeps its current language:
  `pwr` in Rust, `powerbox` in C, `power-desktop` in C++, `powercpu` in Assembly and C.
- Build scripts and tooling use the Apache-2.0 license.

## Workflow

1. Open an issue that describes the problem or feature.
2. Fork the repo and make a branch.
3. Run `make check` before you open a pull request.
4. Keep one pull request for one change.

## Commit messages

Use one short line that says what changed, for example:

```
pwr: route gcc install to the ubuntu container
```
