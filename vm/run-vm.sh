#!/usr/bin/env bash
# Boot the power-base image in QEMU with virtio-gpu.
# Requires: qemu-system-x86_64, qemu-img, and a built disk image in out/.
set -euo pipefail

DISK="${POWEROS_DISK:-out/poweros.qcow2}"
MEM="${POWEROS_MEM:-8G}"
CPUS="${POWEROS_CPUS:-4}"
# QEMU display and GPU device. The default works on KVM hosts without
# OpenGL/virgl. For GL, set POWEROS_VGA=virtio-vga-gl and
# POWEROS_DISPLAY=gtk,gl=on. Use POWEROS_DISPLAY=none on a headless host.
DISPLAY_MODE="${POWEROS_DISPLAY:-gtk}"
VGA_DEVICE="${POWEROS_VGA:-virtio-vga}"

if [ ! -f "$DISK" ]; then
    echo "run-vm: disk image not found: $DISK" >&2
    echo "run-vm: build one first, for example: sudo bootc install to-disk --via-img localhost/poweros/base:latest $DISK" >&2
    exit 1
fi

exec qemu-system-x86_64 \
    -enable-kvm -cpu host -smp "$CPUS" -m "$MEM" \
    -drive "file=$DISK,if=virtio,format=qcow2" \
    -device "$VGA_DEVICE" -display "$DISPLAY_MODE" \
    -device virtio-net-pci,netdev=n0 -netdev user,id=n0 \
    -device qemu-xhci -device usb-kbd -device usb-tablet \
    -boot menu=on
