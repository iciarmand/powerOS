# powerOS installer plan

This document describes how to install powerOS on a disk. It has two parts:
the first installer script, and the plan for the next steps.

## Goal

Install the Layer 1 host image (`power-base`) to a disk, so that the machine
boots into powerOS. The host image comes from a container image. The installer
writes that image to the disk with `bootc`.

No package install happens on the target disk. The disk gets an exact copy of
the image, and later updates come from `bootc upgrade`.

## First installer script

The first step is `scripts/install-to-disk.sh`. It is a small wrapper around
`bootc install to-disk`.

```bash
sudo scripts/install-to-disk.sh /dev/sdX
```

What the script does:

1. Checks that the target is a block device.
2. Shows the image, the filesystem and the target disk.
3. Asks for a typed `yes` before it erases the disk (skip with `--yes`).
4. Runs `bootc install to-disk --via-img <image> --filesystem <fs> <device>`.

Options:

| Option | Meaning |
|---|---|
| `--image IMG` | Source image. Default: `localhost/poweros/base:latest` |
| `--filesystem FS` | `xfs` or `ext4`. Default: `xfs` |
| `--wipe` | Allow install on a disk that already has data |
| `--yes` | Do not ask for confirmation |
| `--dry-run` | Print the command and exit |

Environment variables: `IMAGE`, `BOOTC`, `POWEROS_FILESYSTEM`.

The script must run on a system that has `bootc`. That is a live powerOS system,
or any bootc-capable host.

## How to run the first install (manual test)

1. Start a host with a spare disk (or a VM disk) and boot a bootc-capable
   live environment.
2. Get the powerOS repository on that host.
3. Build or pull the image: `localhost/poweros/base:latest`.
4. Run `sudo scripts/install-to-disk.sh --yes /dev/sdX`.
5. Boot from the disk.
6. Check the first boot: `pwr status`, `powerbox help`, `powercpu`,
   `docker info`, and that `podman` is absent.

## Planned steps

### Step 1: script and plan (this change)

- [x] `docs/installer.md` (this file)
- [x] `scripts/install-to-disk.sh`

### Step 2: VM image build

- [ ] Script `scripts/build-vm-image.sh`: make a disk image with
      `bootc install to-disk --via-img`, then convert it to `qcow2`.
- [ ] Run the install in CI or in a container, so no physical host is needed.
- [ ] Test boot in QEMU with UEFI (`OVMF`) and `virtio-gpu`.
- [ ] Publish the VM image as a release file.

### Step 3: installer environment

- [ ] Make an installer image: the host image plus the install script and a
      small menu (disk choice, filesystem, confirmation).
- [ ] Support UEFI and BIOS boot.
- [ ] Check Secure Boot signing requirements.
- [ ] Add optional disk encryption (LUKS) with `bootc install to-disk
      --block-setup tpm2-luks` or an explicit passphrase.

### Step 4: installer UI in Rust

- [ ] Add an `installer/` Rust crate that uses the same checks as the script.
- [ ] Do not shell out to Bash for logic; call `bootc` directly.
- [ ] Show clear warnings before any disk write.

## Disk layout

`bootc install to-disk` makes this layout by default:

| Partition | Use |
|---|---|
| ESP (FAT32) | Boot loader files |
| `/boot` | Kernel and initramfs |
| root | The host image, read-only, with an overlay for local state |

## Safety rules

- The script never guesses a disk. The user must give the device path.
- The script asks for a typed `yes` before it writes.
- The script refuses to run as non-root, except with `--dry-run`.
- A disk with existing data needs `--wipe`.

## Risks

| Risk | Notes |
|---|---|
| Data loss | The install erases the target disk. Confirmation is required. |
| Dual boot | Not supported in the first version. It needs manual partition setup. |
| Image pull | A fresh install needs network access to pull the image, unless it runs from a local image. |
| Secure Boot | The default boot loader is unsigned for powerOS. Document what is needed. |
| Hardware | GPU and audio forwarding are not tested on real hardware yet. |

## Test plan

| Test | How |
|---|---|
| Script syntax | `bash -n scripts/install-to-disk.sh`, run by `make check` |
| Usage errors | No device, unknown option, missing device: exit 2 |
| Dry run | `--dry-run` prints the exact `bootc` command and exits 0 |
| Refusal on non-root | Run as a normal user: exit 1 |
| Refusal on non-block device | Exit 1 and show the path |
| Real install | QEMU with a qcow2 disk and UEFI |
| First boot | Tools run, Podman absent, Docker present |
