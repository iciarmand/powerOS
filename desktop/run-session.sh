#!/usr/bin/env bash
# Start the containerized GNOME session on the host Wayland display.
# The host passes the Wayland socket, the GPU devices and the audio socket.
set -euo pipefail

export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/$(id -u)}"
export WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-0}"
export XDG_SESSION_TYPE=wayland
export XDG_CURRENT_DESKTOP=GNOME

if [ ! -S "${XDG_RUNTIME_DIR}/${WAYLAND_DISPLAY}" ]; then
    echo "power-desktop: no Wayland socket at ${XDG_RUNTIME_DIR}/${WAYLAND_DISPLAY}" >&2
    exit 1
fi

exec dbus-run-session -- gnome-session --session=ubuntu
