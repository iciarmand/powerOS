#!/usr/bin/env bash
# Build the powerOS installer ISO from the host image.
#
# Usage: scripts/build-iso.sh [options]
# Options:
#   --image IMAGE    host image (default: localhost/poweros/base:latest)
#   --output FILE    output ISO file (default: out/poweros-install.iso)
#   --skip-build     do not rebuild the host image first
#   -h, --help       show this help
# Environment:
#   DOCKER, IMAGE, BUILDER_IMAGE, BUILDER_BASE, REGISTRY_IMAGE,
#   REGISTRY_PORT, REGISTRY_NAME, STORAGE_VOLUME
#
# How it works:
#   1. Make the host image (make base) unless --skip-build is given.
#   2. Start a local Docker registry on 127.0.0.1 and push the image to it.
#   3. Copy the image into a containers-storage volume with skopeo.
#   4. Run bootc-image-builder --type iso against that volume.
#      The ISO contains an Anaconda installer for the host image.
#
# Needs: Docker (with privileged containers), network access and curl.
# On Ubuntu with kernel.apparmor_restrict_unprivileged_userns=1, the script
# uses sudo to relax that setting for the build and restores it afterwards.
set -euo pipefail

cd "$(dirname "$0")/.."

DOCKER="${DOCKER:-docker}"
IMAGE="${IMAGE:-localhost/poweros/base:latest}"
OUTPUT="${OUTPUT:-out/poweros-install.iso}"
BUILDER_IMAGE="${BUILDER_IMAGE:-localhost/poweros/iso-builder:latest}"
BUILDER_BASE="${BUILDER_BASE:-quay.io/centos-bootc/bootc-image-builder:latest}"
REGISTRY_IMAGE="${REGISTRY_IMAGE:-registry:2}"
REGISTRY_PORT="${REGISTRY_PORT:-5000}"
REGISTRY_HOST="127.0.0.1:${REGISTRY_PORT}"
REGISTRY_NAME="${REGISTRY_NAME:-poweros-registry}"
STORAGE_VOLUME="${STORAGE_VOLUME:-poweros-containers-storage}"
SUDO="${SUDO:-sudo}"
SKIP_BUILD=0
APPARMOR_SYSCTL="kernel.apparmor_restrict_unprivileged_userns"
APPARMOR_RELAXED=0

usage() {
    sed -n '2,22p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
    echo "build-iso: $*" >&2
    exit 1
}

usage_error() {
    echo "build-iso: $*" >&2
    echo "build-iso: try --help" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --image)
            [ "$#" -ge 2 ] || usage_error "--image needs a value"
            IMAGE="$2"
            shift 2
            ;;
        --output)
            [ "$#" -ge 2 ] || usage_error "--output needs a value"
            OUTPUT="$2"
            shift 2
            ;;
        --skip-build)
            SKIP_BUILD=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            usage_error "unknown argument: $1"
            ;;
    esac
done

[ -n "$OUTPUT" ] || usage_error "empty output path"
command -v "$DOCKER" >/dev/null 2>&1 || die "Docker not found: $DOCKER"
command -v curl >/dev/null 2>&1 || die "curl not found"

# The storage name is also the image reference that the installed system
# records for updates, so it must not contain the local registry port.
STORAGE_REF="${IMAGE}"

if [ "$SKIP_BUILD" != "1" ]; then
    echo "== build host image =="
    make base
fi

# Keep the storage volume between runs. Remove the registry on exit and
# put the AppArmor setting back if this run changed it.
cleanup() {
    "$DOCKER" rm -f "$REGISTRY_NAME" >/dev/null 2>&1 || true
    if [ "$APPARMOR_RELAXED" = "1" ]; then
        $SUDO sysctl -w "${APPARMOR_SYSCTL}=1" >/dev/null 2>&1 || true
    fi
}
trap cleanup EXIT

echo "== start local registry on ${REGISTRY_HOST} =="
"$DOCKER" rm -f "$REGISTRY_NAME" >/dev/null 2>&1 || true
"$DOCKER" run -d --name "$REGISTRY_NAME" \
    -p "127.0.0.1:${REGISTRY_PORT}:5000" "$REGISTRY_IMAGE" >/dev/null

ready=0
for _ in $(seq 1 30); do
    if curl -fsS "http://${REGISTRY_HOST}/v2/" >/dev/null 2>&1; then
        ready=1
        break
    fi
    sleep 1
done
[ "$ready" = "1" ] || die "local registry did not start on ${REGISTRY_HOST}"

echo "== push image to local registry =="
"$DOCKER" tag "$IMAGE" "${REGISTRY_HOST}/poweros/base:latest"
"$DOCKER" push "${REGISTRY_HOST}/poweros/base:latest" >/dev/null

echo "== build ISO builder image =="
"$DOCKER" build --build-arg "BUILDER_BASE=${BUILDER_BASE}" \
    -f installer/Containerfile -t "$BUILDER_IMAGE" . >/dev/null

echo "== copy image into containers-storage =="
"$DOCKER" volume create "$STORAGE_VOLUME" >/dev/null
"$DOCKER" run --rm --privileged --network host \
    -v "${STORAGE_VOLUME}:/var/lib/containers/storage" \
    --entrypoint /usr/bin/skopeo "$BUILDER_IMAGE" \
    copy --src-tls-verify=false \
    "docker://${REGISTRY_HOST}/poweros/base:latest" \
    "containers-storage:${STORAGE_REF}"

work_dir="$(dirname "$OUTPUT")/iso-build"
rm -rf "$work_dir"
mkdir -p "$work_dir"

# Ubuntu 24.04+ confines bubblewrap (used by osbuild stages) with AppArmor when
# unprivileged user namespaces are restricted. Relax that for this build only.
if [ -r "/proc/sys/$(echo "$APPARMOR_SYSCTL" | tr '.' '/')" ]; then
    if [ "$(cat "/proc/sys/$(echo "$APPARMOR_SYSCTL" | tr '.' '/')")" = "1" ]; then
        echo "== relax AppArmor userns restriction for this build (restored after) =="
        $SUDO sysctl -w "${APPARMOR_SYSCTL}=0" >/dev/null
        APPARMOR_RELAXED=1
    fi
fi

echo "== build installer ISO (this takes some minutes) =="
# --cgroupns=host and the host cgroup mount let the inner podman run inside
# the builder container on a cgroup v2 host.
"$DOCKER" run --rm --privileged --cgroupns=host --network host \
    -v /sys/fs/cgroup:/sys/fs/cgroup:rw \
    -v "${STORAGE_VOLUME}:/var/lib/containers/storage" \
    -v "$(pwd)/${work_dir}:/output" \
    "$BUILDER_IMAGE" build \
    --type iso \
    --output /output \
    --log-level info \
    "$STORAGE_REF"

iso="$work_dir/bootiso/install.iso"
[ -f "$iso" ] || die "builder finished but $iso is missing"

mkdir -p "$(dirname "$OUTPUT")"
cp "$iso" "$OUTPUT"
echo "build-iso: wrote $OUTPUT ($(du -h "$OUTPUT" | cut -f1))"
