"""Hồi quy tên vật phẩm và đồng bộ phòng bằng fixture độc lập."""
import json
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch

import sync_sect_rooms as sync


class RoomSyncTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        self.client, self.server, self.out = (self.root / n for n in ("client", "server", "out"))
        self.manifest = json.loads(sync.MANIFEST.read_text())
        for folder in self.manifest["maps"].values():
            self.put(self.client, "maps/" + folder + ".wor", b"[MAIN]\nrect=1,2,3,4\n")
            self.put(self.client, "maps/" + folder + "/v_001/002_region_c.dat", struct.pack("<III", 1, 0, 0))
            self.put(self.server, "maps/" + folder + "/v_001/002_region_s.dat", struct.pack("<III", 1, 0, 0))
        self.registry = self.put(self.out, "server/maps/worldset.ini", b"[Init]\nCount=1\n[World]\nWorld00=53\n")
        rows = "[List]\n" + "\n".join(f"{mid}={folder}" for mid, folder in self.manifest["maps"].items())
        self.put(self.out, "server/settings/maplist.ini", rows.encode())
        self.quest = (b'\xef\xbb\xbf' + '名称\t道具种类\t具体类别\t动画文件名\t对应物件索引\t宽度\t高度\t说明文字\t详细类别\r\n'.encode()
                      + sync.NAMES[b"429"][0] + b'\t4\t429\tspr/a.spr\t378\t1\t1\tdesc A\t1\r\n'
                      + sync.NAMES[b"432"][0] + b'\t4\t432\tspr/b.spr\t378\t1\t1\tdesc B\t1\r\n'
                      + b'Other\t4\t400\tspr/c.spr\t378\t1\t1\tkeep\t1\r\n')
        for side in ("client", "server"):
            self.put(self.out, side + "/settings/item/questkey.txt", self.quest)

    def put(self, root, rel, raw):
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        return path

    def run_cli(self, *extra):
        with patch("sys.argv", ["sync_sect_rooms", str(self.client), str(self.server), "--output", str(self.out), *extra]):
            return sync.main()

    def test_only_two_name_cells_change_preserving_bom_eol_and_other_columns(self):
        fixed = sync.fix_names(self.quest)
        expected = self.quest
        for original, wanted in sync.NAMES.values():
            expected = expected.replace(original, wanted)
        self.assertEqual(fixed, expected)
        self.assertEqual(sync.fix_names(fixed), fixed)

    def test_all_eight_rooms_are_idempotent_and_keep_registered_map53(self):
        self.assertEqual(self.run_cli(), 0)
        first = {str(p): p.read_bytes() for p in self.out.rglob("*") if p.is_file()}
        self.assertEqual(self.run_cli(), 0)
        self.assertEqual(first, {str(p): p.read_bytes() for p in self.out.rglob("*") if p.is_file()})
        self.assertEqual(sync.common.check_worldset(self.registry.read_bytes(), [53, *map(int, self.manifest["maps"])]), [])

    def test_missing_default_source_never_publishes_rooms_or_item_edits(self):
        (self.client / "maps" / (self.manifest["maps"]["63"] + ".wor")).unlink()
        before = self.registry.read_bytes()
        self.assertEqual(self.run_cli(), 1)
        self.assertEqual(self.registry.read_bytes(), before)
        self.assertEqual((self.out / "server/settings/item/questkey.txt").read_bytes(), self.quest)
        self.assertFalse((self.out / "server/maps" / (self.manifest["maps"]["107"] + ".wor")).exists())

    def test_explicit_four_room_subset_is_reported_without_registering_missing_rooms(self):
        (self.client / "maps" / (self.manifest["maps"]["63"] + ".wor")).unlink()
        report = self.root / "report.json"
        self.assertEqual(self.run_cli("--report", str(report), "--maps", "107", "108", "156", "157"), 0)
        self.assertEqual(json.loads(report.read_text())["unselected_maps"], ["63", "64", "88", "89"])
        self.assertEqual(sync.common.check_worldset(self.registry.read_bytes(), [63, 64, 88, 89]), [63, 64, 88, 89])

    def test_unknown_item_name_aborts_before_any_write(self):
        self.put(self.out, "server/settings/item/questkey.txt", self.quest.replace(sync.NAMES[b"429"][0], b"custom name"))
        before = self.registry.read_bytes()
        self.assertEqual(self.run_cli(), 1)
        self.assertEqual(self.registry.read_bytes(), before)
        self.assertFalse((self.out / "server/maps" / (self.manifest["maps"]["107"] + ".wor")).exists())

    def test_wrong_header_aborts_before_room_or_item_writes(self):
        bad = self.quest.replace('名称'.encode(), b'UnknownColumn', 1)
        self.put(self.out, "client/settings/item/questkey.txt", bad)
        before = {str(p): p.read_bytes() for p in self.out.rglob("*") if p.is_file()}
        self.assertEqual(self.run_cli(), 1)
        self.assertEqual(before, {str(p): p.read_bytes() for p in self.out.rglob("*") if p.is_file()})

    def test_truncated_target_row_aborts_before_room_or_item_writes(self):
        bad = self.quest.replace(b'desc A\t1\r\n', b'desc A\r\n')
        self.put(self.out, "server/settings/item/questkey.txt", bad)
        before = {str(p): p.read_bytes() for p in self.out.rglob("*") if p.is_file()}
        self.assertEqual(self.run_cli(), 1)
        self.assertEqual(before, {str(p): p.read_bytes() for p in self.out.rglob("*") if p.is_file()})


if __name__ == "__main__":
    unittest.main()
