# powerOS installer ISO and VM disk image

This document describes how to make the powerOS install images and how to
use them. There are two image types, both built from the Layer 1 host image
(`power-base`):

- `iso`: a bootable Anaconda installer. Write it to a USB stick or boot it
  in a VM, then install powerOS on a disk.
- `qcow2`: a VM disk image with powerOS already installed. Boot it directly
  in QEMU or another hypervisor.

## Build an image

On a machine with Docker:

```bash
make iso                    # writes out/poweros-install.iso
make qcow2                  # writes out/poweros.qcow2
# or
./scripts/build-image.sh --type iso
./scripts/build-image.sh --type qcow2
```

Options for `scripts/build-image.sh`:

| Option | Meaning |
|---|---|
| `--type TYPE` | `iso` (installer ISO) or `qcow2` (VM disk). Default: `iso` |
| `--image IMG` | Host image. Default: `localhost/poweros/base:latest` |
| `--output FILE` | Output file. Default: `out/poweros-install.iso` or `out/poweros.qcow2` |
| `--skip-build` | Do not run `make base` first |
| `--help` | Show the usage text |

Environment variables: `DOCKER`, `IMAGE`, `BUILDER_IMAGE`, `BUILDER_BASE`,
`BUILDER_CONFIG`, `REGISTRY_IMAGE`, `REGISTRY_PORT`, `REGISTRY_NAME`,
`STORAGE_VOLUME`.

The ISO build mounts `installer/config.toml` as `/config.toml` in the builder
container. This file sets the ISO volume label:

```toml
[customizations.iso]
volume_id = "powerOS-0.1-Installer"
```

It also sets the install kickstart. When custom kickstart contents are
given, `bootc-image-builder` does not add its default settings. The
kickstart in `installer/config.toml` therefore sets `lang`, `keyboard`,
`timezone` and `network` itself. It does not set `rootpw` or a user: with
root authentication set in the kickstart, Anaconda treats the install as
complete and starts automatic installation without user input. Without it,
Anaconda stops at the interactive summary (`User interaction required on
spoke Root Account`) so the user can create an account and set the root
password. The host image also has a default administrator account,
`power` with password `power` (change it with `passwd`), for the prebuilt
qcow2 image and as a fallback. On the login screen the system extension
`poweros-login@poweros.org` shows the date/time with a plain `:` (the
installed fonts lack the Unicode ratio separator that GNOME uses) and masks
typed passwords with `*`.

### ISO label and boot menu

The ISO volume label comes from `installer/config.toml`. The boot menu text
comes from the host image's `/usr/lib/os-release` (`base/os-release`):
`NAME="powerOS"` gives menu entries such as `Install powerOS 10`, and
`VERSION_ID="10"` keeps the CentOS Stream 10 package and repo compatibility.
`PRETTY_NAME="powerOS 0.1"` sets the installed GRUB menu entry, the systemd
console welcome message and the `pwr status` host image name. The installed
system also reports `ID="poweros"` in `/etc/os-release`.

### Logo and icon

The powerOS icon and wordmark live in `base/logo/`. The script
`scripts/make-logo-assets.py` generates them from the source logo
`poweros-dark-ribbon-logo.png` in the repo root (`python3
scripts/make-logo-assets.py`). The P mark makes the app icons; the full logo
makes the logo and boot images; the mark and wordmark side by side make
`sidebar-logo.png`. The host image installs the icon and sets
`LOGO="poweros-logo"` in `/usr/lib/os-release`.

The Rust tool `powerbrand` (`powerbrand/`, built into `/usr/bin/powerbrand`)
rewrites the CentOS identity files to powerOS at image build time:
`/usr/lib/os-release`, `/etc/poweros-release`, `/etc/centos-release`,
`/etc/issue`, `/etc/issue.net`, and the leftover CentOS/Fedora logos and
wallpapers. The initramfs is rebuilt after `powerbrand apply` so the initrd
release identity (`/usr/lib/initrd-release`) is powerOS too.

For the ISO, `installer/Containerfile` copies `base/logo` and
`base/os-release` into the builder and patches osbuild's
`org.osbuild.anaconda` stage. The stage replaces the CentOS Stream branding in
the installer tree before the install image squashfs is made:
`/usr/lib/os-release`, the Anaconda sidebar and top bar images
(`sidebar-logo.png`, `sidebar-bg.png`, `topbar-bg.png`), the
`fedora-logo-icon` / `system-logo-icon` icons, and the `centos-logos` files.
The Anaconda installer then shows the powerOS logo and name.

### Image builder repos

`bootc-image-builder` resolves the distro definitions from os-release `ID`
and then from `ID_LIKE`. powerOS sets `ID="poweros"` and
`ID_LIKE="centos rhel fedora"`, so the builder uses the `centos-10`
package set. It also looks up its embedded repos by `ID-VERSION_ID`
(`poweros-10`) and has no `ID_LIKE` fallback, so `scripts/build-image.sh`
passes the CentOS Stream 10 BaseOS, AppStream and CRB repos to the ISO
build with `--force-repo`. These repos supply only the installer
environment packages, not the installed host image.

### How the build works

The script does these steps:

1. Builds the host image: `make base`.
2. Starts a local Docker registry on `127.0.0.1` and pushes the host image
   to it.
3. Builds the image builder from `installer/Containerfile` (based on
   `bootc-image-builder`).
4. Copies the image into a `containers-storage` volume with `skopeo`.
   `skopeo` runs inside the builder container, so the host needs no Podman.
5. Runs `bootc-image-builder --type iso` (or `--type qcow2`) in a privileged
   container. This writes `bootiso/install.iso` (Anaconda installer) or
   `qcow2/disk.qcow2` (VM disk).
6. Moves the result to the output file.

Needs: Docker with privileged containers, network access, about 15 GB of
free disk space, and `curl`.

The build runs on a cgroup v2 host. The script passes `--cgroupns=host` and
mounts `/sys/fs/cgroup` so the inner `podman` of the builder works.

### Podman in the qcow2 build

The host image removes the `podman` command, but the qcow2 build runs
`bootc install to-filesystem` inside the target image's `/usr` (osbuild
mounts the target `/usr` read-only in its sandbox). `bootc` needs `podman`
for container image storage. `installer/Containerfile` patches
osbuild's `buildroot.py` to copy the builder's `/usr/bin/podman`,
`/usr/libexec/podman` and `libsubid.so.5` into the build tree before each
stage starts. The installed system comes from the target container image,
so it still has no `podman` command.

### Ubuntu and AppArmor

On Ubuntu 24.04 and newer, the AppArmor profile `unpriv_bwrap` attaches to
`/usr/bin/bwrap` and blocks mounts inside the osbuild stage sandbox (kernel
7.0 gives `mount: /run/osbuild/tree/dev: permission denied`). The project
does not patch the host. Instead:

- `installer/Containerfile` renames the builder's `bwrap` binary to
  `bwrap-poweros` and points osbuild at it, so the profile does not attach.
  (The same file has the podman patch described above.)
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
    -device virtio-vga -display gtk \
    -device virtio-net-pci,netdev=n0 -netdev user,id=n0 \
    -boot order=d
```

Then `make vm` boots the installed disk (`out/poweros.qcow2`).

### Boot the prebuilt VM image

```bash
make qcow2       # writes out/poweros.qcow2
make vm          # boots out/poweros.qcow2 in QEMU
```

The qcow2 image has the host image installed and boots to a login prompt.
The console shows the network address and the login prompt. Log in as
`power` with password `power`; change it with `passwd`.

### Install

1. Boot the ISO. The Anaconda installer starts.
2. Create a user and set the root password in the summary, pick the target
   disk and start the install. Anaconda deploys the `power-base` host image
   to the disk with `bootc`.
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

## Secure Boot and disk encryption

### Secure Boot

The boot files on the ISO and on the installed disk come from CentOS Stream
10 packages (shim and GRUB). powerOS has no signing key of its own, and the
ISO install test ran with Secure Boot off. To boot with Secure Boot on, a
machine needs a powerOS key enrolled in firmware (for example with
`mokutil`, which is in the host image) and the powerOS boot files signed
with that key. This is not done yet. For tests, turn Secure Boot off in the
firmware setup.

### Disk encryption (LUKS)

The ISO kickstart installs plain XFS partitions without encryption:

```
autopart --nohome --type=plain --fstype=xfs
```

`bootc` can run on LUKS: set up the encrypted root with Anaconda (`--encrypted`
in a kickstart) or `systemd-cryptsetup`, mount it, then run `bootc install
to-filesystem`. `bootc` also has `--block-setup tpm2-luks`, but the bootc
docs do not recommend it for new systems: TPM PCR values can change and lock
the system out, so a recovery key is required. powerOS does not set up LUKS
yet. A full-disk encrypted install needs a custom kickstart and installer
flow, and a test on real hardware or a VM with a TPM2 emulator.

## Status

### Done

- [x] `base/` installs `bootc` and keeps the `podman` command removed
- [x] `scripts/build-image.sh` builds `out/poweros-install.iso` and
      `out/poweros.qcow2` (`make iso`, `make qcow2`)
- [x] qcow2 VM image built with `bootc-image-builder --type qcow2`:
      1.4 GB, UEFI boot checked, `docker.service` active, `podman` absent
- [x] CI release workflow (`.github/workflows/release.yml`) builds both
      images and publishes them as release files (`v*` tags, manual run).
      GitHub limits release files to 2 GiB, so the ISO is split into 1900 MiB
      parts (`cat poweros-install.iso.part-* > poweros-install.iso`).
      Verified in runs `52394541714` (manual) and `52400533055` (tag
      `v0.1.0-dev`); release files: `poweros-install.iso.part-00`,
      `poweros-install.iso.part-01`, `poweros.qcow2`, `README.txt`,
      `SHA256SUMS`.
- [x] Branded release: run `52412981713` (tag `v0.1.0-dev` moved to
      `8465e4e`) rebuilt the ISO and qcow2 from the branded host image and
      replaced the release files. The joined release ISO matches
      `SHA256SUMS`, shows volume ID `powerOS-0.1-Installer`, and the boot
      menu has `Install powerOS 10`. It booted in QEMU with UEFI (OVMF),
      showed the `Install powerOS 10` menu entry, installed to a 25 GB test
      disk, and reached `Install finished` (QEMU exit 0). The new qcow2 was
      not booted.
- [x] Anaconda installer ISO built from `localhost/poweros/base:latest`:
      2.1 GB, ISO 9660 bootable, BIOS (eltorito) and UEFI (`BOOTX64.EFI`),
      kernel/initrd and an OCI image payload in `/container` (`out/poweros-install.iso`)
- [x] Branded ISO: volume ID `powerOS-0.1-Installer`, boot menu `Install powerOS 10`;
      QEMU UEFI install with the branded ISO reached `Install finished`, and the
      installed disk has `NAME="powerOS"` in `/usr/lib/os-release`
- [x] `make iso` target
- [x] Boot the ISO in QEMU with UEFI (`OVMF`) and complete an install on a
      test disk
- [x] Check the first boot of the installed system (Docker active, `pwr`,
      `powerbox`, `powercpu`, `bootc` and `docker` run, `podman` absent)
- [x] Clean second boot of the installed disk (`docker.service` starts)
- [x] Installer kickstart sets `lang`, `keyboard`, `timezone` and `network`
      (bootc-image-builder does not add its defaults when custom contents are
      set). It no longer sets `rootpw`, so Anaconda stops at the summary and
      lets the user create an account instead of jumping straight to install.
- [x] Default administrator account `power` (password `power`, wheel group)
      in the host image for console login on the qcow2 image and as a fallback.
- [x] Rebuilt ISO tested with QEMU UEFI + PVSCSI disk (VMware-style) and
      QEMU BIOS + SATA disk: install reported `Install finished`; the installed
      system booted to the powerOS login prompt and mounted `/`, `/boot` and
      `/boot/efi`

### Remaining

- [ ] Test on real hardware (x86_64 first, then aarch64)
- [x] Give the ISO a powerOS label (`powerOS-0.1-Installer`), boot menu
      text (`Install powerOS 10`) and version (`powerOS 0.1`)
- [x] Disk encryption (LUKS) and Secure Boot notes (see above)
- [ ] Installer UI in Rust: call `bootc` directly, without Bash logic

### VMware disks

The installer kernel and initrd include the storage drivers for VMware, SATA,
NVMe, virtio and common RAID controllers (`vmw_pvscsi`, `mptsas`, `mptspi`,
`mpt3sas`, `megaraid_sas`, `smartpqi`, `hpsa`, `mpi3mr`, `ahci`, `ata_piix`,
`nvme`, `virtio_blk`, `virtio_scsi`). The ISO boot menu passes these modules
in `rd.driver.pre`, so dracut loads them before it scans for disks. The host
image has the same drivers, so the installed system also boots on those
controllers.

If a VMware VM still does not show its disk:

1. Check that the virtual disk is attached and that the SCSI controller type
   is "VMware Paravirtual" (PVSCSI) or "LSI Logic SAS".
2. Use an empty disk, or let the installer clear it. The kickstart runs
   `zerombr` and `clearpart --all --initlabel` to clear old partition tables,
   then `autopart --nohome --type=plain --fstype=xfs`.
3. Check the kernel messages in the installer. Switch to a text console with
   Ctrl+Alt+F2 and run `dmesg | grep -i pvscsi` and `lsblk`. The disk must
   appear there.

The kickstart has `network` and automatic partitioning, but no root password
or user, so Anaconda stops at the summary for user creation. With a PVSCSI
disk in QEMU the installer detects `/dev/sda`, and after the user creates an
account the install reaches `Install finished`.

## Risks

| Risk | Notes |
|---|---|
| Unclean power off | An abrupt QEMU kill during a test left Docker's bbolt store bad (`dockerd` panic: page check failed). From a clean install and clean shutdown, Docker starts on every boot. |
| Secure Boot | The boot files come from CentOS Stream 10 packages and are not signed with a powerOS key. Test with Secure Boot off; see the Secure Boot section. |
| Disk encryption | The ISO installs plain unencrypted XFS partitions. LUKS needs a custom kickstart; see the LUKS section. |
| Dual boot | Not supported in the first version. |
| Network | Anaconda may need network access during install. |
| Update source | The installed system records `localhost/poweros/base:latest` as its update source. A public registry or `pwr` repo config is needed later. |
| Hardware | GPU and audio forwarding are not tested on real hardware yet. |

## Test plan

| Test | How |
|---|---|
| Script syntax | `bash -n scripts/build-image.sh`, run by `make check` |
| Usage errors | Unknown option or type: exit 2 |
| ISO file | `out/poweros-install.iso` exists and has ISO 9660 boot data (checked) |
| qcow2 file | `out/poweros.qcow2` exists, booted in QEMU with UEFI, Docker active, `podman` absent (checked) |
| Install in VM | QEMU + UEFI (OVMF), 25 GB qcow2 disk, 4 GB RAM, serial log: `Install finished` seen, QEMU exit 0 after reboot (passed) |
| VMware-style install | Rebuilt ISO in QEMU: UEFI + PVSCSI disk and BIOS + SATA disk; `/dev/sda` detected, automatic installation ran without user input, `Install finished` (passed). The BIOS/SATA system booted to the login prompt; the UEFI/PVSCSI installed disk booted on virtio (QEMU OVMF cannot read files from its PVSCSI device) |
| First boot | Tools run, `bootc` present, `podman` absent, Docker active: `pwr status`, `powerbox help`, `powercpu`, `bootc status`, `docker info` -> `server=29.10.2` (passed) |
| Second boot | Clean shutdown, then boot again: `docker.service` starts (passed) |
| ISO branding | `xorriso` shows volume ID `powerOS-0.1-Installer`, grub.cfg menu `Install powerOS 10`; QEMU UEFI install reports `Install finished`; installed `/usr/lib/os-release` has `NAME="powerOS"` (passed) |
| Logo and icon | `base/logo` assets installed in the base image and in the ISO install image (`sidebar-logo.png`, `sidebar-bg.png`, `poweros-logo` icons, `LOGO="poweros-logo"`) (built and checked) |

Test commands used:

```bash
qemu-img create -f qcow2 out/vm-test/poweros-test.qcow2 25G
cp /usr/share/OVMF/OVMF_VARS_4M.fd out/vm-test/OVMF_VARS.fd
qemu-system-x86_64 -enable-kvm -cpu host -smp 4 -m 4096 \
    -drive if=pflash,format=raw,readonly=on,file=/usr/share/OVMF/OVMF_CODE_4M.fd \
    -drive if=pflash,format=raw,file=out/vm-test/OVMF_VARS.fd \
    -drive file=out/poweros-install.iso,format=raw,media=cdrom \
    -drive file=out/vm-test/poweros-test.qcow2,format=qcow2,if=virtio \
    -device virtio-net-pci,netdev=n0 -netdev user,id=n0 \
    -display none -serial file:out/vm-test/install2-serial.log -monitor none -no-reboot
```

The installer reboots with `reboot --eject`. Add `console=ttyS0,115200` to
`/boot/loader/entries/ostree-1.conf` to see boot messages on the serial log.
