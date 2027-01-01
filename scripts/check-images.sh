#!/usr/bin/env bash
# Build the powerOS images and check the tools inside them.
#
# Usage: scripts/check-images.sh [base] [ubuntu] [desktop]
#        (no arguments checks all three images)
# Environment:
#   SKIP_BUILD=1      use the local images, do not build them
#   DOCKER=docker     container runtime
#   IMAGE_PREFIX=localhost/poweros
set -euo pipefail

cd "$(dirname "$0")/.."

DOCKER="${DOCKER:-docker}"
IMAGE_PREFIX="${IMAGE_PREFIX:-localhost/poweros}"
SKIP_BUILD="${SKIP_BUILD:-0}"

failures=0
checks=0

run_in() {
    "$DOCKER" run --rm --entrypoint /bin/sh "$1" -c "$2"
}

check() {
    local label="$1"
    shift
    checks=$((checks + 1))
    if "$@" >/dev/null 2>&1; then
        echo "ok: $label"
    else
        echo "FAIL: $label" >&2
        failures=$((failures + 1))
    fi
}

# Pass when the command inside the image fails (the tool must be absent).
check_absent() {
    local label="$1" img="$2" cmd="$3"
    checks=$((checks + 1))
    if run_in "$img" "$cmd" >/dev/null 2>&1; then
        echo "FAIL: $label" >&2
        failures=$((failures + 1))
    else
        echo "ok: $label"
    fi
}

build() {
    local target="$1"
    if [ "$SKIP_BUILD" = "1" ]; then
        return 0
    fi
    echo "== build: $target =="
    make "$target"
}

check_base() {
    local img="$IMAGE_PREFIX/base:latest"
    build base
    check "base: pwr runs" run_in "$img" 'pwr version | grep -q "^pwr "'
    check "base: powerbox runs" run_in "$img" 'powerbox help | grep -q "^Usage: powerbox"'
    check "base: powercpu prints features" run_in "$img" 'powercpu | grep -q "^features:"'
    check "base: powercpu reports the host arch" run_in "$img" 'powercpu --short | grep -qE "^(x86_64|aarch64)$"'
    check "base: Docker Engine is installed" run_in "$img" 'command -v docker && rpm -q docker-ce'
    check "base: bootc is installed" run_in "$img" 'command -v bootc && bootc --version'
    check "base: os-release is powerOS" run_in "$img" 'grep -qx "NAME=\"powerOS\"" /etc/os-release && grep -qx "ID=\"poweros\"" /etc/os-release && grep -qx "PRETTY_NAME=\"powerOS 0.1\"" /etc/os-release && ! grep -qi centos /etc/os-release'
    check "base: powerbrand runs" run_in "$img" 'powerbrand version | grep -q "^powerbrand "'
    check "base: release and issue files are powerOS" run_in "$img" \
        'grep -q "powerOS" /etc/poweros-release && ! grep -qi centos /etc/poweros-release /etc/centos-release /etc/issue'
    check "base: login and boot logos are powerOS" run_in "$img" \
        'cmp -s /usr/share/pixmaps/poweros-gdm-logo.png /usr/share/poweros/logo/poweros-gdm-logo.png && cmp -s /usr/share/pixmaps/bootloader/bootlogo_128.png /usr/share/poweros/logo/bootlogo_128.png && cmp -s /usr/share/pixmaps/fedora-logo.png /usr/share/poweros/logo/poweros-logo.png'
    check "base: initramfs identity is powerOS" run_in "$img" \
        'k=$(ls /usr/lib/modules | head -1); lsinitrd -f usr/lib/initrd-release "/usr/lib/modules/$k/initramfs.img" | grep -q "PRETTY_NAME=\"powerOS 0.1" && ! lsinitrd -f usr/lib/initrd-release "/usr/lib/modules/$k/initramfs.img" | grep -qi centos'
    check "base: VMware storage drivers are present" run_in "$img" \
        'k=$(ls /usr/lib/modules | head -1); for m in vmw_pvscsi mptsas mptspi mpt3sas ahci ata_piix nvme; do modinfo -k "$k" "$m" >/dev/null || exit 1; done'
    check_absent "base: Podman is removed" "$img" 'command -v podman'
    check "base: bootc label is set" \
        sh -c "$DOCKER image inspect --format '{{index .Config.Labels \"containers.bootc\"}}' '$img' | grep -qx 1"
}

check_ubuntu() {
    local img="$IMAGE_PREFIX/ubuntu:26.04"
    build ubuntu
    check "ubuntu: release is Ubuntu" run_in "$img" 'grep -qx "ID=ubuntu" /etc/os-release'
    check "ubuntu: APT is present" run_in "$img" 'command -v apt-get'
    check "ubuntu: gcc is present" run_in "$img" 'gcc --version'
    check "ubuntu: git is present" run_in "$img" 'git --version'
    check "ubuntu: user power exists" run_in "$img" 'id power'
    check_absent "ubuntu: bootc is absent" "$img" 'command -v bootc'
}

check_desktop() {
    local img="$IMAGE_PREFIX/desktop:latest"
    build desktop
    check "desktop: launcher --help" \
        sh -c "$DOCKER run --rm '$img' --help | grep -q '^Usage: power-desktop-session'"
    check "desktop: gnome-session is present" run_in "$img" 'command -v gnome-session'
    check "desktop: gnome-shell is present" run_in "$img" 'command -v gnome-shell'
    check "desktop: user power exists" run_in "$img" 'id power'
    check "desktop: --check reports the missing socket" \
        sh -c "$DOCKER run --rm '$img' --check 2>&1 | grep -q 'no Wayland socket'"
}

if [ "$#" -eq 0 ]; then
    set -- base ubuntu desktop
fi

for target in "$@"; do
    case "$target" in
        base) check_base ;;
        ubuntu) check_ubuntu ;;
        desktop) check_desktop ;;
        *)
            echo "check-images: unknown image: $target" >&2
            exit 2
            ;;
    esac
done

if [ "$failures" -gt 0 ]; then
    echo "check-images: $failures of $checks checks failed" >&2
    exit 1
fi
echo "check-images: all $checks checks passed"
