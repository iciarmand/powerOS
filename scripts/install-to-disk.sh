#!/usr/bin/env bash
# Install the powerOS host image to a disk with bootc.
#
# Usage: sudo scripts/install-to-disk.sh [options] DEVICE
# Options:
#   --image IMG        source image (default: localhost/poweros/base:latest)
#   --filesystem FS    xfs or ext4 (default: xfs)
#   --wipe             allow install on a disk that has data
#   --yes              do not ask for confirmation
#   --dry-run          print the bootc command and exit
#   -h, --help         show this help
# Environment:
#   IMAGE, BOOTC, POWEROS_FILESYSTEM
set -euo pipefail

IMAGE="${IMAGE:-localhost/poweros/base:latest}"
BOOTC="${BOOTC:-bootc}"
FILESYSTEM="${POWEROS_FILESYSTEM:-xfs}"
ASSUME_YES=0
DRY_RUN=0
WIPE=0

usage() {
    sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'
}

die() {
    echo "install-to-disk: $*" >&2
    exit 1
}

usage_error() {
    echo "install-to-disk: $*" >&2
    echo "install-to-disk: try --help" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --image)
            [ "$#" -ge 2 ] || usage_error "--image needs a value"
            IMAGE="$2"
            shift 2
            ;;
        --filesystem)
            [ "$#" -ge 2 ] || usage_error "--filesystem needs a value"
            FILESYSTEM="$2"
            shift 2
            ;;
        --wipe)
            WIPE=1
            shift
            ;;
        --yes)
            ASSUME_YES=1
            shift
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --)
            shift
            break
            ;;
        -?*)
            usage_error "unknown option: $1"
            ;;
        *)
            break
            ;;
    esac
done

[ "$#" -eq 1 ] || usage_error "give exactly one target device"
[ -n "$1" ] || usage_error "empty target device"
DEVICE="$1"

case "$FILESYSTEM" in
    xfs|ext4) ;;
    *) usage_error "filesystem must be xfs or ext4: $FILESYSTEM" ;;
esac

if [ "$DRY_RUN" != "1" ]; then
    if [ "$(id -u)" -ne 0 ]; then
        die "run as root, for example: sudo $0 $*"
    fi
    if [ ! -b "$DEVICE" ]; then
        die "not a block device: $DEVICE"
    fi
    if ! command -v "$BOOTC" >/dev/null 2>&1; then
        die "bootc not found ($BOOTC); run this on a live powerOS or bootc host"
    fi
    if [ "$WIPE" != "1" ] && command -v lsblk >/dev/null 2>&1; then
        if lsblk -nr -o TYPE -m "$DEVICE" 2>/dev/null | grep -q '^part$'; then
            die "$DEVICE has partitions; use another disk or add --wipe"
        fi
    fi
fi

CMD=("$BOOTC" install to-disk --via-img "$IMAGE" --filesystem "$FILESYSTEM")
if [ "$WIPE" = "1" ]; then
    CMD+=(--wipe)
fi
CMD+=("$DEVICE")

echo "install-to-disk: image:      $IMAGE"
echo "install-to-disk: filesystem: $FILESYSTEM"
echo "install-to-disk: target:     $DEVICE"
echo "install-to-disk: command:    ${CMD[*]}"

if [ "$DRY_RUN" = "1" ]; then
    exit 0
fi

if [ "$ASSUME_YES" != "1" ]; then
    echo "install-to-disk: this ERASES all data on $DEVICE" >&2
    printf "Type 'yes' to continue: " >&2
    read -r answer
    if [ "$answer" != "yes" ]; then
        echo "install-to-disk: aborted" >&2
        exit 1
    fi
fi

exec "${CMD[@]}"
