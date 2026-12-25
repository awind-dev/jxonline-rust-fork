"""Kiểm tra toàn bộ manifest và bảo toàn script chung khi đồng bộ Đường Môn."""
import json
from pathlib import Path
import struct
import tempfile
import unittest

import sync_quest_data as sync


class TangmenManifestTests(unittest.TestCase):
    def test_manifest_can_be_recreated_without_overwriting_shared_lua(self):
        manifest = json.loads(Path(__file__).with_name("tangmen_data_manifest.json").read_text())
        with tempfile.TemporaryDirectory() as tmp:
            client, server, out = (Path(tmp) / p for p in ("client", "server", "out"))
            def put(root, rel, content):
                p = root / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_bytes(content)
                return p
            for rel in manifest["scripts"]:
                put(server, rel, b"function main() end\n")
            for folder in manifest["maps"].values():
                put(client, f"maps/{folder}.wor", b"[MAIN]\nrect=1,2,3,4\n")
                put(client, f"maps/{folder}/v_001/002_region_c.dat", struct.pack("<III", 1, 0, 0))
                put(server, f"maps/{folder}/v_001/002_region_s.dat", struct.pack("<III", 1, 0, 0))
            shared = "script/中原北区/天忍教/天忍教室内3/npc/trnpc08/trnpc08.lua"
            original = b"-- ban va Thien Nhan\nfunction main() end\n"
            keep = put(out, "server/" + shared, original)
            outside = put(out, "server/script/other_faction.lua", b"keep other school")
            writes, report = sync.plan(client, server, out, manifest)
            self.assertEqual(report["missing_includes"], [])
            self.assertNotIn(keep, writes)
            sync.commit_files(writes)
            self.assertEqual(keep.read_bytes(), original)
            self.assertEqual(outside.read_bytes(), b"keep other school")
            self.assertEqual(sync.plan(client, server, out, manifest)[0], {})

    def test_manifest_covers_cave_producers_and_cross_school_reward(self):
        manifest = json.loads(Path(__file__).with_name("tangmen_data_manifest.json").read_text())
        scripts = manifest["scripts"]
        self.assertEqual(len(scripts), len(set(scripts)))
        for name in ("tmenemy06_1.lua", "tmenemy06_2.lua", "tmobj02.lua", "tmenemy08_1.lua", "tmenemy08_2.lua", "tmenemy08_3.lua", "tmnpc11.lua", "tmnpc13.lua", "tmnpc14.lua", "trnpc08.lua"):
            self.assertTrue(any(p.endswith("/" + name) for p in scripts), name)
        self.assertFalse(any(p.startswith("script/task/150skilltask/") for p in scripts))


if __name__ == "__main__":
    unittest.main()
