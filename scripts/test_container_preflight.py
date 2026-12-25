"""Dữ liệu thiếu phải dừng trước khi tạo RoleDB hoặc chạy dịch vụ."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class ContainerPreflightTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name)
        self.data = self.base / "server"
        (self.data / "maps").mkdir(parents=True)
        (self.data / "settings").mkdir()
        self.roles = self.base / "roles"
        self.marker = self.base / "service-started"
        binaries = self.base / "bin"
        binaries.mkdir()
        fake = binaries / "goddess"
        fake.write_text('#!/bin/sh\nprintf called > "$TEST_MARKER"\nexit 90\n')
        fake.chmod(0o755)
        self.env = dict(os.environ, JX_SERVER_DATA=str(self.data), JX_GODDESS_DIR=str(self.roles),
                        JX_INTERNAL_TOKEN="fixture-only", TEST_MARKER=str(self.marker),
                        PATH=str(binaries) + os.pathsep + os.environ["PATH"])

    def run_launcher(self):
        return subprocess.run(["bash", str(Path(__file__).with_name("start-container.sh").resolve())],
                              cwd=self.base, env=self.env, capture_output=True, text=True, timeout=5)

    def assert_preflight_failure(self, expected):
        result = self.run_launcher()
        self.assertNotEqual(result.returncode, 0)
        self.assertIn(expected, result.stderr)
        self.assertFalse(self.roles.exists())
        self.assertFalse(self.marker.exists())

    def test_empty_directories_are_not_prepared_runtime(self):
        self.assert_preflight_failure("worldset.ini")

    def test_missing_maplist_never_starts_roledb(self):
        (self.data / "maps/worldset.ini").write_text("[Init]\nCount=1\n")
        self.assert_preflight_failure("maplist.ini")

    def test_empty_registry_is_rejected(self):
        (self.data / "maps/worldset.ini").touch()
        (self.data / "settings/maplist.ini").write_text("[List]\n")
        self.assert_preflight_failure("worldset.ini")

    def test_original_filename_casing_passes_preflight(self):
        (self.data / "maps/WorldSet.ini").write_text("[Init]\nCount=1\n")
        (self.data / "settings/MapList.ini").write_text("[List]\n")
        self.run_launcher()
        self.assertTrue(self.marker.exists(), "must reach the stub service after config checks")
        self.assertTrue(self.roles.is_dir())


if __name__ == "__main__":
    unittest.main()
