"""Fixture độc lập kiểm tra manifest và chốt an toàn trước khi đồng bộ."""
import json
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch

import sync_gaibang as gb
import sync_quest_data as common


class GaibangTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name)
        self.client, self.server, self.out = (self.base / p for p in ("client", "server", "out"))
        self.manifest = json.loads(gb.MANIFEST.read_text())
        for rel in self.manifest["scripts"]:
            self.put(self.server, rel, b"function main() end\n")
        for folder in self.manifest["maps"].values():
            self.put(self.client, f"maps/{folder}.wor", common.BOM + b"[MAIN]\nrect=1,2,3,4\n")
            self.put(self.client, f"maps/{folder}/v_001/002_region_c.dat", struct.pack("<III", 1, 0, 0))
            self.put(self.server, f"maps/{folder}/v_001/002_region_s.dat", struct.pack("<III", 1, 0, 0))
        self.registry = self.put(self.out, "server/maps/worldset.ini", b"[Init]\nCount=1\n[World]\nWorld00=9\n")
        rows = "[List]\n" + "\n".join(f"{mid}={folder}" for mid, folder in self.manifest["maps"].items())
        self.put(self.out, "server/settings/maplist.ini", rows.encode())

    def put(self, root, rel, raw):
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        return path

    def run_cli(self, *extra):
        args = ["sync_gaibang", str(self.client), str(self.server), "--output", str(self.out), *extra]
        with patch("sys.argv", args):
            return gb.main()

    def test_full_manifest_is_repeatable_and_keeps_other_factions_and_map9(self):
        shared = self.put(self.out, "server/script/global/skills_table.lua", b"-- translated add_gb; other factions unchanged")
        other = self.put(self.out, "server/script/other_faction.lua", b"keep")
        before = shared.read_bytes(), other.read_bytes()
        self.assertEqual(self.run_cli(), 0)
        snapshot = {p.relative_to(self.out): p.read_bytes() for p in self.out.rglob("*") if p.is_file()}
        self.assertEqual(self.run_cli(), 0)
        self.assertEqual(snapshot, {p.relative_to(self.out): p.read_bytes() for p in self.out.rglob("*") if p.is_file()})
        self.assertEqual((shared.read_bytes(), other.read_bytes()), before)
        self.assertEqual(common.check_worldset(self.registry.read_bytes(), [9, 177, 178, 180]), [])
        self.assertEqual(set(self.manifest["maps"]), {"177", "178", "180"})

    def test_missing_exact_cao_script_is_not_replaced_by_cave_namesake(self):
        (self.server / self.manifest["required_source"]).unlink()
        self.assertTrue((self.server / "script/江南区/临安/御花园山洞/npc/路人_曹公公.lua").exists())
        before = self.registry.read_bytes()
        report = self.base / "report.json"
        self.assertEqual(self.run_cli("--report", str(report)), 1)
        self.assertEqual(json.loads(report.read_text())["missing_sources"], [self.manifest["required_source"]])
        self.assertEqual(self.registry.read_bytes(), before)
        self.assertFalse((self.out / "server/script").exists())

    def test_post_shxt_include_blocks_every_write_even_when_dependency_exists(self):
        rel = self.manifest["scripts"][0]
        self.put(self.server, rel, b'function main() Include("script/task/150skilltask/g_task.lua") end')
        self.put(self.out, "server/script/task/150skilltask/g_task.lua", b"-- existing later-era library")
        before = self.registry.read_bytes()
        self.assertEqual(self.run_cli(), 1)
        self.assertEqual(self.registry.read_bytes(), before)
        self.assertFalse((self.out / "server" / rel).exists())

    def test_inventory_has_hashes_and_does_not_copy_or_register_maps(self):
        before = self.registry.read_bytes()
        report = self.base / "report.json"
        self.assertEqual(self.run_cli("--inventory", "--report", str(report)), 0)
        data = json.loads(report.read_text())
        self.assertEqual(len(data["files"]), len(self.manifest["scripts"]))
        self.assertTrue(all(len(row["sha256"]) == 64 for row in data["files"]))
        self.assertEqual(self.registry.read_bytes(), before)
        self.assertFalse((self.out / "server/script").exists())

    def test_dot_components_cannot_hide_post_shxt_include(self):
        rel = self.manifest["scripts"][0]
        self.put(self.out, "server/script/task/150skilltask/g_task.lua", b"-- later-era library")
        before = self.registry.read_bytes()
        for ref in ("./script/task/150skilltask/g_task.lua", "script/task/./150skilltask/g_task.lua"):
            with self.subTest(ref=ref):
                self.put(self.server, rel, f'Include("{ref}")'.encode())
                self.assertEqual(self.run_cli(), 1)
                self.assertFalse((self.out / "server" / rel).exists())
                self.assertEqual(self.registry.read_bytes(), before)

    def test_check_and_unsafe_report_never_write_runtime(self):
        before = self.registry.read_bytes()
        self.assertEqual(self.run_cli("--check"), 0)
        self.assertEqual(self.registry.read_bytes(), before)
        self.assertEqual(self.run_cli("--inventory", "--report", str(self.out / "report.json")), 1)
        self.assertFalse((self.out / "report.json").exists())

    def test_manifest_covers_all_ten_assassins_and_missing_source(self):
        scripts = self.manifest["scripts"]
        self.assertEqual(len(scripts), len(set(scripts)))
        self.assertIn(self.manifest["required_source"], scripts)
        for i in range(1, 11):
            self.assertTrue(any(p.endswith(f"战斗_神秘杀手{i:02}.lua") for p in scripts))
        self.assertFalse(any("150skilltask" in p or "lv120skill" in p for p in scripts))


if __name__ == "__main__":
    unittest.main()
