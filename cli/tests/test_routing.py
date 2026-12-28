"""Tests for pwr routing and command building."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

from poweros import backends, routing  # noqa: E402


class TestClassify(unittest.TestCase):
    def test_app_goes_to_flatpak(self):
        r = routing.classify("firefox")
        self.assertEqual(r.backend, routing.FLATPAK)

    def test_dev_goes_to_ubuntu(self):
        r = routing.classify("gcc")
        self.assertEqual(r.backend, routing.UBUNTU)

    def test_system_goes_to_host(self):
        r = routing.classify("kernel")
        self.assertEqual(r.backend, routing.HOST)
        self.assertEqual(routing.classify("docker-ce").backend, routing.HOST)

    def test_unknown_defaults_to_flatpak(self):
        r = routing.classify("some-new-app")
        self.assertEqual(r.backend, routing.FLATPAK)
        self.assertIn("unknown", r.reason)

    def test_case_and_space_are_normalized(self):
        r = routing.classify("  Firefox ")
        self.assertEqual(r.package, "firefox")
        self.assertEqual(r.backend, routing.FLATPAK)

    def test_empty_name_is_rejected(self):
        with self.assertRaises(ValueError):
            routing.classify("   ")


class TestOverride(unittest.TestCase):
    def test_snap_override(self):
        r = routing.route("firefox", routing.SNAP)
        self.assertEqual(r.backend, routing.SNAP)

    def test_ubuntu_override_on_app(self):
        r = routing.route("firefox", routing.UBUNTU)
        self.assertEqual(r.backend, routing.UBUNTU)

    def test_bad_override(self):
        with self.assertRaises(ValueError):
            routing.route("firefox", "podman")


class TestCommands(unittest.TestCase):
    def test_flatpak_command(self):
        argv = backends.command_for(routing.Route(routing.FLATPAK, "firefox", ""))
        self.assertEqual(argv[:2], ["flatpak", "install"])
        self.assertIn("firefox", argv)

    def test_snap_command(self):
        argv = backends.command_for(routing.Route(routing.SNAP, "firefox", ""))
        self.assertEqual(argv, ["snap", "install", "firefox"])

    def test_host_explanation_mentions_bootc(self):
        text = backends.explain_host("kernel")
        self.assertIn("packages.txt", text)


if __name__ == "__main__":
    unittest.main()
