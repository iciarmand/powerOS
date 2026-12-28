"""pwr command line interface."""

import argparse
import os
import platform
import shutil
import subprocess
import sys

from . import __version__, backends, routing

EPILOG = """backends:
  host      system packages -> host image (bootc)
  ubuntu    dev packages    -> Ubuntu 26.04 container (apt inside)
  flatpak   applications    -> Flathub (default)
  snap      applications    -> Snap store

examples:
  pwr install firefox              routes to Flatpak
  pwr install gcc                  routes to Ubuntu container
  pwr install --snap firefox       forces Snap
  pwr install --dev ripgrep        forces Ubuntu container
  pwr install --host kernel        explains the host build path
  pwr upgrade --dry-run            shows the upgrade plan
  pwr search image editor
  pwr status
"""


def cmd_install(args: argparse.Namespace) -> int:
    override = args.backend
    for package in args.packages:
        try:
            r = routing.route(package, override)
        except ValueError as exc:
            print(f"pwr: {exc}", file=sys.stderr)
            return 2

        print(f"pwr: {r.package} -> {r.backend} ({r.reason})")
        if r.backend == routing.HOST:
            print(backends.explain_host(r.package))
            plan = backends.command_for(r)
        else:
            plan = backends.command_for(r)

        if args.dry_run:
            backends.run(plan, dry_run=True)
            continue

        code = backends.run(plan)
        if code != 0:
            return code
    return 0


def cmd_upgrade(args: argparse.Namespace) -> int:
    steps = [
        ("host image", ["bootc", "upgrade"]),
        ("flatpaks", ["flatpak", "update", "-y"]),
    ]
    if args.containers:
        steps.append(("containers", ["docker", "pull", backends.UBUNTU_IMAGE]))
    for label, argv in steps:
        print(f"pwr: upgrade {label}")
        code = backends.run(argv, dry_run=args.dry_run)
        if code != 0 and not args.dry_run:
            print(f"pwr: upgrade failed at step: {label}", file=sys.stderr)
            return code
            return code
    return 0


def cmd_search(args: argparse.Namespace) -> int:
    term = args.term
    tools = [
        ("flatpak", ["flatpak", "search", term]),
        ("snap", ["snap", "find", term]),
        ("ubuntu", ["docker", "run", "--rm", backends.UBUNTU_IMAGE,
                     "apt-cache", "search", term]),
        ("host", ["dnf", "search", term]),
    ]
    any_ran = False
    for label, argv in tools:
        if not shutil.which(argv[0]):
            continue
        any_ran = True
        print(f"== {label} ==")
        if args.dry_run:
            print("[dry-run] " + " ".join(argv))
        else:
            subprocess.call(argv)
    if not any_ran:
        print("pwr: no backend tools found (flatpak, snap, docker, dnf)")
    return 0


def _host_image_version() -> str:
    try:
        with open("/etc/os-release", encoding="utf-8") as fh:
            for line in fh:
                if line.startswith("PRETTY_NAME="):
                    return line.split("=", 1)[1].strip().strip('"')
    except OSError:
        pass
    return "unknown"


def cmd_status(_args: argparse.Namespace) -> int:
    print(f"powerOS pwr {__version__}")
    print(f"host image: {_host_image_version()}")
    print(f"kernel:     {platform.release()} ({platform.machine()})")
    print(f"pwr:        {os.path.abspath(sys.argv[0])}")
    for name, argv in [
        ("docker", ["docker", "--version"]),
        ("containerd", ["containerd", "--version"]),
        ("nerdctl", ["nerdctl", "--version"]),
        ("flatpak", ["flatpak", "--version"]),
        ("snap", ["snap", "--version"]),
        ("powerbox", ["powerbox", "help"]),
    ]:
        path = shutil.which(argv[0])
        state = "not found" if path is None else "ok"
        print(f"{name + ':':<11}{state}")
    if shutil.which("powerbox"):
        print("\npowerbox containers:")
        subprocess.call(["powerbox", "list"])
    return 0


def cmd_version(_args: argparse.Namespace) -> int:
    print(f"pwr {__version__}")
    return 0


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="pwr",
        description="powerOS unified package and update interface",
        epilog=EPILOG,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("-n", "--dry-run", action="store_true",
                        help="print backend commands without running them")
    sub = parser.add_subparsers(dest="command")

    p_install = sub.add_parser("install", help="install a package via the right backend")
    p_install.add_argument("packages", nargs="+", help="package name(s)")
    group = p_install.add_mutually_exclusive_group()
    group.add_argument("--host", dest="backend", action="store_const",
                       const=routing.HOST, help="force host image backend")
    group.add_argument("--ubuntu", "--dev", dest="backend", action="store_const",
                       const=routing.UBUNTU, help="force Ubuntu container backend")
    group.add_argument("--flatpak", dest="backend", action="store_const",
                       const=routing.FLATPAK, help="force Flatpak backend")
    group.add_argument("--snap", dest="backend", action="store_const",
                       const=routing.SNAP, help="force Snap backend")
    p_install.set_defaults(func=cmd_install)

    p_upgrade = sub.add_parser("upgrade", help="update host image and flatpaks")
    p_upgrade.add_argument("--containers", action="store_true",
                           help="also pull the Ubuntu container image")
    p_upgrade.set_defaults(func=cmd_upgrade)

    p_search = sub.add_parser("search", help="search all backends")
    p_search.add_argument("term")
    p_search.set_defaults(func=cmd_search)

    p_status = sub.add_parser("status", help="show host, runtime and backend status")
    p_status.set_defaults(func=cmd_status)

    p_version = sub.add_parser("version", help="show pwr version")
    p_version.set_defaults(func=cmd_version)

    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if not getattr(args, "command", None):
        parser.print_help()
        return 0
    return args.func(args)
