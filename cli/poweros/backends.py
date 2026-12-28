"""Build and run backend commands."""

import shutil
import subprocess

from . import routing

UBUNTU_IMAGE = "localhost/poweros/ubuntu:26.04"


def command_for(route: routing.Route) -> list[str]:
    """Return the argv for a route. No side effects."""
    pkg = route.package
    if route.backend == routing.FLATPAK:
        return ["flatpak", "install", "-y", "--noninteractive", "flathub", pkg]
    if route.backend == routing.SNAP:
        return ["snap", "install", pkg]
    if route.backend == routing.UBUNTU:
        if shutil.which("powerbox"):
            return ["powerbox", "enter", UBUNTU_IMAGE, "--",
                    "sudo", "apt-get", "install", "-y", pkg]
        return ["docker", "run", "--rm", "-it", UBUNTU_IMAGE,
                "sudo", "apt-get", "install", "-y", pkg]
    if route.backend == routing.HOST:
        # Host rootfs is immutable: RPMs must be baked into the image.
        return ["bootc", "upgrade"]
    raise ValueError(f"unknown backend: {route.backend}")


def explain_host(package: str) -> str:
    return (
        f"'{package}' is a host package. The host rootfs is immutable, so it "
        "cannot be installed at runtime. Add it to base/packages.txt and "
        "rebuild the host image with 'make base && bootc upgrade'."
    )


def run(argv: list[str], dry_run: bool = False) -> int:
    printable = " ".join(argv)
    if dry_run:
        print(f"[dry-run] {printable}")
        return 0
    try:
        return subprocess.call(argv)
    except FileNotFoundError:
        print(f"pwr: command not found: {argv[0]}", flush=True)
        return 127
