#!/usr/bin/env bash
# Build a powerOS install image from the host image.
#
# Usage: scripts/build-image.sh [options]
# Options:
#   --type TYPE      iso (Anaconda installer) or qcow2 (VM disk) (default: iso)
#   --image IMAGE    host image (default: localhost/poweros/base:latest)
#   --output FILE    output file (default: out/poweros-install.iso or out/poweros.qcow2)
#   --skip-build     do not rebuild the host image first
#   -h, --help       show this help
# Environment:
#   DOCKER, TYPE, IMAGE, OUTPUT, BUILDER_IMAGE, BUILDER_BASE, BUILDER_CONFIG,
#   REGISTRY_IMAGE, REGISTRY_PORT, REGISTRY_NAME, STORAGE_VOLUME
#
# How it works:
#   1. Make the host image (make base) unless --skip-build is given.
#   2. Start a local Docker registry on 127.0.0.1 and push the image to it.
#   3. Build the image builder from installer/Containerfile.
#   4. Copy the image into a containers-storage volume with skopeo.
#   5. Run bootc-image-builder against that volume.
#      iso: Anaconda installer ISO; qcow2: VM disk image.
#
# Needs: Docker (with privileged containers), network access and curl.
# On Ubuntu with kernel.apparmor_restrict_unprivileged_userns=1, the script
# uses sudo to relax that setting for the build and restores it afterwards.
set -euo pipefail

cd "$(dirname "$0")/.."

DOCKER="${DOCKER:-docker}"
TYPE="${TYPE:-iso}"
IMAGE="${IMAGE:-localhost/poweros/base:latest}"
OUTPUT="${OUTPUT:-}"
BUILDER_IMAGE="${BUILDER_IMAGE:-localhost/poweros/iso-builder:latest}"
BUILDER_BASE="${BUILDER_BASE:-quay.io/centos-bootc/bootc-image-builder:latest}"
BUILDER_CONFIG="${BUILDER_CONFIG:-installer/config.toml}"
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
    sed -n '2,/^$/p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
    echo "build-image: $*" >&2
    exit 1
}

usage_error() {
    echo "build-image: $*" >&2
    echo "build-image: try --help" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --type)
            [ "$#" -ge 2 ] || usage_error "--type needs a value"
            TYPE="$2"
            shift 2
            ;;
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

case "$TYPE" in
    iso)
        [ -n "$OUTPUT" ] || OUTPUT="out/poweros-install.iso"
        BUILDER_RESULT="bootiso/install.iso"
        ;;
    qcow2)
        [ -n "$OUTPUT" ] || OUTPUT="out/poweros.qcow2"
        BUILDER_RESULT="qcow2/disk.qcow2"
        ;;
    *)
        usage_error "unknown type: $TYPE (use iso or qcow2)"
        ;;
esac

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

echo "== build image builder ==="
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

work_dir="$(dirname "$OUTPUT")/image-build-${TYPE}"
if [ -e "$work_dir" ]; then
    rm -rf "$work_dir" 2>/dev/null || $SUDO rm -rf "$work_dir"
fi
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

# The ISO uses installer/config.toml for its volume label (bootc-image-builder
# reads /config.toml inside the container). The qcow2 type does not use it.
CONFIG_MOUNT=()
if [ "$TYPE" = "iso" ] && [ -f "$BUILDER_CONFIG" ]; then
    CONFIG_MOUNT=(-v "$(pwd)/${BUILDER_CONFIG}:/config.toml:ro")
fi

# bootc-image-builder looks up its embedded package repos by os-release
# ID-VERSION_ID ("poweros-10") and does not fall back to ID_LIKE. For the
# installer environment, pass the CentOS Stream 10 repos of the host image
# directly. These repos only supply the installer packages, not the payload.
REPO_FLAGS=()
if [ "$TYPE" = "iso" ]; then
    ARCH="$(uname -m)"
    for repo in BaseOS AppStream CRB; do
        REPO_FLAGS+=(--force-repo
            "https://composes.stream.centos.org/stream-10/production/latest-CentOS-Stream/compose/${repo}/${ARCH}/os/")
    done
fi

echo "== build ${TYPE} image (this takes some minutes) =="
# --cgroupns=host and the host cgroup mount let the inner podman run inside
# the builder container on a cgroup v2 host.
"$DOCKER" run --rm --privileged --cgroupns=host --network host \
    -v /sys/fs/cgroup:/sys/fs/cgroup:rw \
    -v "${STORAGE_VOLUME}:/var/lib/containers/storage" \
    -v "$(pwd)/${work_dir}:/output" \
    ${CONFIG_MOUNT[@]+"${CONFIG_MOUNT[@]}"} \
    "$BUILDER_IMAGE" build \
    --type "$TYPE" \
    --output /output \
    ${REPO_FLAGS[@]+"${REPO_FLAGS[@]}"} \
    --log-level info \
    "$STORAGE_REF"

result="$work_dir/$BUILDER_RESULT"
[ -f "$result" ] || die "builder finished but $result is missing"

mkdir -p "$(dirname "$OUTPUT")"
cp "$result" "$OUTPUT"
# The builder writes files as root; best-effort cleanup needs sudo for them.
rm -rf "$work_dir" 2>/dev/null || $SUDO rm -rf "$work_dir" 2>/dev/null || true
echo "build-image: wrote $OUTPUT ($(du -h "$OUTPUT" | cut -f1))"
