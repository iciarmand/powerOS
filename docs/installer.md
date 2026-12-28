# powerOS installer ISO

This document describes how to make the powerOS installer ISO and how to
use it. The ISO is a bootable installer. It contains the Layer 1 host image
(`power-base`) plus the Anaconda installer. You can write it to a USB stick
or boot it in a VM, then install powerOS on a disk.

## Build the ISO

On a machine with Docker:

```bash
make iso
# or
./scripts/build-iso.sh
```

The result is `out/poweros-install.iso`.

Options for `scripts/build-iso.sh`:

| Option | Meaning |
|---|---|
| `--image IMG` | Host image. Default: `localhost/poweros/base:latest` |
| `--output FILE` | ISO file. Default: `out/poweros-install.iso` |
| `--skip-build` | Do not run `make base` first |
| `--help` | Show the usage text |

Environment variables: `DOCKER`, `IMAGE`, `BUILDER_IMAGE`, `BUILDER_BASE`,
`REGISTRY_IMAGE`, `REGISTRY_PORT`, `REGISTRY_NAME`, `STORAGE_VOLUME`.

### How the build works

The script does these steps:

1. Builds the host image: `make base`.
2. Starts a local Docker registry on `127.0.0.1` and pushes the host image
   to it.
3. Builds the ISO builder image from `installer/Containerfile` (based on
   `bootc-image-builder`).
4. Copies the image into a `containers-storage` volume with `skopeo`.
   `skopeo` runs inside the builder container, so the host needs no Podman.
5. Runs `bootc-image-builder --type iso` in a privileged container. This
   writes `bootiso/install.iso` (Anaconda installer) from the image.
6. Copies the ISO to `out/poweros-install.iso`.

Needs: Docker with privileged containers, network access, about 15 GB of
free disk space, and `curl`.

The build runs on a cgroup v2 host. The script passes `--cgroupns=host` and
mounts `/sys/fs/cgroup` so the inner `podman` of the builder works.

### Ubuntu and AppArmor

On Ubuntu 24.04 and newer, the AppArmor profile `unpriv_bwrap` attaches to
`/usr/bin/bwrap` and blocks mounts inside the osbuild stage sandbox (kernel
7.0 gives `mount: /run/osbuild/tree/dev: permission denied`). The project
does not patch the host. Instead:

- `installer/Containerfile` renames the builder's `bwrap` binary to
  `bwrap-poweros` and points osbuild at it, so the profile does not attach.
- If `kernel.apparmor_restrict_unprivileged_userns` is `1`, the script uses
  `sudo sysctl` to set it to `0` for the build and restores it on exit.

## Use the ISO

### Write to a USB stick

```bash
sudo dd if=out/poweros-install.iso of=/dev/sdX bs=4M status=progress oflag=sync
```

Check the device path first. `dd` erases the whole stick.

### Boot in a VM

```bash
qemu-system-x86_64 -enable-kvm -m 4096 -cpu host \
    -drive file=out/poweros-install.iso,format=raw,media=cdrom \
    -drive file=out/poweros.qcow2,format=qcow2,if=virtio \
    -device virtio-vga-gl -display gtk,gl=on \
    -device virtio-net-pci,netdev=n0 -netdev user,id=n0 \
    -boot order=d
```

Then `make vm` boots the installed disk.

### Install

1. Boot the ISO. The Anaconda installer starts.
2. Pick the target disk and start the install. Anaconda deploys the
   `power-base` host image to the disk with `bootc`.
3. Reboot from the disk.
4. First boot checks: `pwr status`, `powerbox help`, `powercpu`,
   `docker info`, and `podman` is absent.

## Host image requirement: `bootc`

The host image must contain the `bootc` package. `bootc-image-builder` needs
it to read the install configuration (`bootc install print-configuration`),
and the booted system needs it for `bootc upgrade`.

`bootc` requires the `podman` and `skopeo` packages. The base image keeps
those packages as dependencies, but removes the `podman` command
(`/usr/bin/podman`) so users use Docker. `scripts/check-images.sh` checks
that `bootc` is present and `podman` is absent.

## Status

### Done

- [x] `base/` installs `bootc` and keeps the `podman` command removed
- [x] `scripts/build-iso.sh` builds `out/poweros-install.iso`
- [x] Anaconda installer ISO built from `localhost/poweros/base:latest`:
      2.1 GB, ISO 9660 bootable, BIOS (eltorito) and UEFI (`BOOTX64.EFI`),
      kernel/initrd and an OCI image payload in `/container` (`out/poweros-install.iso`)
- [x] `make iso` target
- [x] `installer/Containerfile` ISO builder image (bwrap workaround for
      Ubuntu AppArmor)

### Remaining

- [ ] Boot the ISO in QEMU with UEFI (`OVMF`) and complete an install on a
      test disk
- [ ] Check the first boot of the installed system
- [ ] Test on real hardware (x86_64 first, then aarch64)
- [ ] Build the ISO in CI and publish it as a release file
- [ ] Build a VM disk image (`qcow2`) from the same image
- [ ] Give the ISO a powerOS label, boot menu text and version
- [ ] Disk encryption (LUKS) and Secure Boot notes
- [ ] Installer UI in Rust: call `bootc` directly, without Bash logic

## Risks

| Risk | Notes |
|---|---|
| Boot not tested | The ISO file is built and checked, but no boot, install or first boot was tested yet. |
| Secure Boot | The default boot loader is unsigned for powerOS. |
| Dual boot | Not supported in the first version. |
| Network | Anaconda may need network access during install. |
| Update source | The installed system records `localhost/poweros/base:latest` as its update source. A public registry or `pwr` repo config is needed later. |
| Hardware | GPU and audio forwarding are not tested on real hardware yet. |

## Test plan

| Test | How |
|---|---|
| Script syntax | `bash -n scripts/build-iso.sh`, run by `make check` |
| Usage errors | Unknown option: exit 2 |
| ISO file | `out/poweros-install.iso` exists and has ISO 9660 boot data (checked) |
| Install in VM | QEMU + UEFI, install to a qcow2 disk, boot it |
| First boot | Tools run, `bootc` present, `podman` absent, Docker present |
