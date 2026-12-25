"""Hồi quy đồng bộ dữ liệu: dùng fixture độc lập, không cần data/."""
from pathlib import Path
import json
import stat
import struct
import tempfile
import unittest
from unittest.mock import patch

import sync_quest_data as sync


class SyncTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.base = Path(self.tmp.name)
        self.client, self.server, self.out = (self.base / name for name in ("client", "server", "out"))
        self.manifest = {"scripts": ["script/npc.lua"], "maps": {"4": "cave"}}
        self.put(self.server, "script/npc.lua", "function main() end\r\n".encode())
        self.wor = b"[MAIN]\nrect=1,2,3,4\n"
        self.put(self.client, "maps/cave.wor", self.wor)
        self.put(self.server, "maps/cave.wor", b"server-wor")
        self.region = struct.pack("<III", 1, 0, 0)
        self.put(self.client, "maps/cave/v_001/001_region_c.dat", self.region)
        self.put(self.server, "maps/cave/v_001/001_region_s.dat", self.region)

    def put(self, root, rel, raw):
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
        return path

    def plan(self):
        return sync.plan(self.client, self.server, self.out, self.manifest)

    def test_sync_is_repeatable_prefers_client_and_preserves_patches(self):
        writes, report = self.plan()
        self.assertFalse(self.out.exists(), "planning must not write")
        sync.commit_files(writes)
        self.assertEqual((self.out / "server/maps/cave.wor").read_bytes(), self.wor)
        self.assertEqual((self.out / "server/script/npc.lua").read_bytes(), sync.BOM + b"function main() end\r\n")
        custom = self.put(self.out, "server/script/npc.lua", b"-- ban dich va ban va\nfunction main() end")
        writes, _ = self.plan()
        self.assertEqual(writes, {})
        self.assertIn(b"ban va", custom.read_bytes())
        self.assertTrue(any(f["source"].startswith("server 6.0") for f in report["files"]))

    def test_missing_source_is_detected_before_any_write(self):
        (self.client / "maps/cave.wor").unlink()
        (self.server / "maps/cave.wor").unlink()
        with self.assertRaises(sync.SyncError):
            self.plan()
        self.assertFalse(self.out.exists())

    def test_client_only_geometry_is_not_reported_as_server_npcs(self):
        (self.server / "maps/cave/v_001/001_region_s.dat").unlink()
        with self.assertRaisesRegex(sync.SyncError, "NPC/trap"):
            self.plan()
        self.assertFalse(self.out.exists())
        self.manifest["client_only_maps"] = ["4"]
        writes, report = self.plan()
        self.assertEqual(report["client_only_maps"], ["4"])
        self.assertTrue(any(str(p).endswith("server/maps/cave/v_001/001_region_c.dat") for p in writes))

    def test_invalid_script_and_empty_source_fail_before_writing(self):
        for raw in (b"\0", b"\xff", b""):
            self.put(self.server, "script/npc.lua", raw)
            with self.assertRaises(sync.SyncError):
                self.plan()
            self.assertFalse(self.out.exists())

    def test_gbk_and_utf8_bom(self):
        text = "-- 少林\r\nfunction main() end"
        self.assertEqual(sync.script_bytes(text.encode("gbk")), sync.BOM + text.encode())
        self.assertEqual(sync.script_bytes(sync.BOM + text.encode()), sync.BOM + text.encode())

    def test_tcvn3_script_uses_shared_converter(self):
        from convert_data_utf8 import TCVN3
        inverse = {letter: byte for byte, letter in TCVN3.items()}
        text = 'function main() Talk(1,"Xin chào Đường Môn") end\r\n'
        raw = bytes(inverse.get(letter, ord(letter)) for letter in text)
        self.assertEqual(sync.script_bytes(raw), sync.BOM + text.encode())
        self.put(self.server, "script/npc.lua", raw)
        writes, _ = self.plan()
        self.assertEqual(writes[self.out / "server/script/npc.lua"], sync.BOM + text.encode())

    def test_wor_bom_is_accepted_and_preserved(self):
        self.put(self.client, "maps/cave.wor", sync.BOM + self.wor)
        writes, _ = self.plan()
        self.assertEqual(writes[self.out / "server/maps/cave.wor"], sync.BOM + self.wor)

    def test_bad_wor_never_publishes_scripts(self):
        for raw in (b"not a map", b"[MAIN]\nrect=5,6,1,2\n"):
            self.put(self.client, "maps/cave.wor", raw)
            with self.assertRaises(sync.SyncError):
                self.plan()
            self.assertFalse(self.out.exists())

    def test_wor_rect_must_be_unique_and_inside_main(self):
        for raw in (b"[MAIN]\n[Other]\nrect=1,2,3,4\n",
                    b"[MAIN]\nrect=1,2,3,4\nrect=9,8,7,6\n"):
            with self.subTest(raw=raw):
                self.put(self.client, "maps/cave.wor", raw)
                with self.assertRaises(sync.SyncError):
                    self.plan()
                self.assertFalse(self.out.exists())
        sync.validate_wor(sync.BOM + b"[ MAIN ] ; map\nrect = 1,2,3,4 ; bounds\n[Other]\nrect=9,8,7,6\n")

    def test_unsupported_include_escapes_fail_instead_of_changing_the_path(self):
        for text in (r'Include("script/task/\04950skilltask/g_task.lua")',
                     r'Include "script/task/\x3150skilltask/g_task.lua"'):
            with self.subTest(text=text), self.assertRaises(sync.SyncError):
                sync.static_includes(text)

    def test_include_path_normalizes_dot_components_and_rejects_invalid_references(self):
        self.assertEqual(sync.include_path(r"\script\task\./quest.lua"), "script/task/quest.lua")
        for ref in ("", "/./", "script/../quest.lua", "script/quest\0.lua"):
            with self.subTest(ref=ref), self.assertRaises(sync.SyncError):
                sync.include_path(ref)

    def test_external_includes_are_reported_not_imported(self):
        self.put(self.server, "script/npc.lua", b'Include("\\\\script\\\\global\\\\shared.lua")\n')
        writes, report = self.plan()
        self.assertEqual(report["missing_includes"], ["script/global/shared.lua"])
        self.assertFalse(any(p.name == "shared.lua" for p in writes))

    def test_inline_includes_are_checked_without_matching_strings_or_comments(self):
        source = r'''-- Include("ignored1.lua")
local text = 'Include("ignored2.lua")'
--[=[ Include("ignored3.lua") ]=]
if true then Include("\\script\\inline.lua") end
Include 'script/sugar.lua'
function main() Include -- comment between name and argument
([=[\script\long.lua]=]) end
'''
        self.put(self.server, "script/npc.lua", source.encode())
        _, report = self.plan()
        self.assertEqual(report["missing_includes"], ["script/inline.lua", "script/long.lua", "script/sugar.lua"])
        self.assertFalse(self.out.exists())

    def test_dynamic_or_unterminated_include_is_rejected_before_writing(self):
        for source in ('Include(prefix .. "file.lua")', 'Include("folder/" .. name)', 'Include("unfinished)', '--[=[unfinished'):
            self.put(self.server, "script/npc.lua", source.encode())
            with self.assertRaises(sync.SyncError):
                self.plan()
            self.assertFalse(self.out.exists())

    def test_client_script_does_not_require_unused_server_script_tree(self):
        self.put(self.client, "script/npc.lua", b"function main() end")
        (self.server / "script/npc.lua").unlink()
        (self.server / "script").rmdir()
        (self.server / "script").symlink_to(self.base / "outside", target_is_directory=True)
        writes, report = self.plan()
        self.assertEqual(writes[self.out / "server/script/npc.lua"], sync.BOM + b"function main() end")
        self.assertEqual(report["files"][0]["source"], "client SHXT")

    def test_existing_script_does_not_require_either_unused_source_tree(self):
        self.put(self.out, "server/script/npc.lua", b"-- existing patch")
        for root in (self.client, self.server):
            path = root / "script"
            if path.exists():
                (path / "npc.lua").unlink()
                path.rmdir()
            path.symlink_to(self.base / "outside", target_is_directory=True)
        writes, _ = self.plan()
        self.assertNotIn(self.out / "server/script/npc.lua", writes)

    def test_path_traversal_and_symlink_escape_are_rejected(self):
        with self.assertRaises(sync.SyncError):
            sync.safe(self.out, "../outside")
        self.out.mkdir()
        (self.out / "server").symlink_to(self.server, target_is_directory=True)
        with self.assertRaises(sync.SyncError):
            self.plan()

    def test_new_files_reuse_existing_mixed_case_parents(self):
        self.out.mkdir()
        server = self.out / "Server"
        (server / "Maps").mkdir(parents=True)
        writes, _ = self.plan()
        self.assertIn(server / "Maps/cave.wor", writes)
        self.assertNotIn(self.out / "server/maps/cave.wor", writes)
        sync.commit_files(writes)
        self.assertEqual(self.plan()[0], {})

    def test_case_collision_is_rejected(self):
        self.out.mkdir()
        # Model Linux's two distinct names even on a case-insensitive host.
        with patch.object(Path, "iterdir", return_value=iter([self.out / "Server", self.out / "server"])), self.assertRaises(sync.SyncError):
            sync.safe(self.out, "server/script/npc.lua")

    def test_truncated_region_cannot_enable_world(self):
        for raw in (b"bad", struct.pack("<I", 32), struct.pack("<III", 1, 999, 2048)):
            self.put(self.server, "maps/cave/v_001/001_region_s.dat", raw)
            with self.assertRaises(sync.SyncError):
                self.plan()
            self.assertFalse(self.out.exists())

    def test_publish_failure_rolls_back_and_keeps_concurrent_edit(self):
        a, b = self.out / "a", self.out / "b"
        self.put(self.out, "b", b"concurrent")
        with self.assertRaises(FileExistsError):
            sync.commit_files({a: b"new", b: b"stale"})
        self.assertFalse(a.exists())
        self.assertEqual(b.read_bytes(), b"concurrent")
        self.assertEqual(list(self.out.glob(".quest-sync-*")), [])

    def test_worldset_rejects_wrong_count_or_duplicate_and_adds_missing_world(self):
        raw = b"[Init]\nCount=2\n[World]\nWorld00=4\nWorld01=103\n"
        self.assertEqual(sync.check_worldset(raw, [4, 103]), [])
        updated = sync.register_worlds(raw, [4, 103, 107])
        self.assertEqual(sync.check_worldset(updated, [4, 103, 107]), [])
        self.assertEqual(sync.register_worlds(updated, [4, 103, 107]), updated)
        for raw in (
            b"[Init]\nCount=3\n[World]\nWorld00=4\nWorld01=103\n",
            b"[Init]\nCount=2\n[World]\nWorld00=4\nWorld00=103\n",
            b"[Init]\nCount=2\n[World]\nWorld00=4\nWorld01=4\n",
            b"[Init]\nCount=1\n[World]\nWorld0=4\n",
        ):
            with self.assertRaises(sync.SyncError):
                sync.check_worldset(raw, [4, 103])

    def test_registry_update_rolls_back_and_detects_concurrent_change(self):
        registry = self.put(self.out, "worldset.ini", b"old")
        blocked = self.put(self.out, "existing", b"keep")
        with self.assertRaises(FileExistsError):
            sync.commit_files({registry: b"new", blocked: b"oops"}, {registry: b"old"})
        self.assertEqual(registry.read_bytes(), b"old")
        with self.assertRaises(sync.SyncError):
            sync.commit_files({registry: b"new"}, {registry: b"stale"})
        self.assertEqual(registry.read_bytes(), b"old")

    def test_registry_preserves_permissions_and_other_sections(self):
        raw = b"[Other]\r\nCount=999\r\n[Init]\r\nCount=1 ; keep\r\n[World]\r\nWorld00=4\r\n"
        updated = sync.register_worlds(raw, [4, 107])
        self.assertIn(b"[Other]\r\nCount=999", updated)
        self.assertIn(b"Count=2 ; keep", updated)
        self.assertEqual(sync.check_worldset(updated, [4, 107]), [])
        registry = self.put(self.out, "worldset.ini", raw)
        registry.chmod(0o640)
        sync.commit_files({registry: updated}, {registry: raw})
        self.assertEqual(stat.S_IMODE(registry.stat().st_mode), 0o640)

    def test_maplist_must_match_registered_ids(self):
        sync.check_maplist(b"[List]\n4=cave\n", {"4": "cave"})
        for raw in (b"[List]\n4=wrong\n", b"[Other]\n4=cave\n", b"[List]\n4=cave\n4=cave\n"):
            with self.assertRaises(sync.SyncError):
                sync.check_maplist(raw, {"4": "cave"})
    def test_cli_check_and_missing_dependency_never_write(self):
        manifest = self.put(self.base, "manifest.json", json.dumps(self.manifest).encode())
        self.put(self.out, "server/maps/worldset.ini", b"[Init]\nCount=1\n[World]\nWorld00=4\n")
        self.put(self.out, "server/settings/maplist.ini", b"[List]\n4=cave\n")
        args = ["sync_tangmen", str(self.client), str(self.server), "--output", str(self.out), "--check"]
        with patch.object(sync, "MANIFEST", manifest), patch("sys.argv", args):
            self.assertEqual(sync.main(), 0)
        self.assertFalse((self.out / "server/script/npc.lua").exists())
        self.put(self.server, "script/npc.lua", b'Include("\\\\script\\\\missing.lua")\n')
        with patch.object(sync, "MANIFEST", manifest), patch("sys.argv", args[:-1]):
            self.assertEqual(sync.main(), 1)
        self.assertFalse((self.out / "server/script/npc.lua").exists())


if __name__ == "__main__":
    unittest.main()
