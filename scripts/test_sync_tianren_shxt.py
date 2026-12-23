"""Kiểm chứng bản vá dữ liệu u33b, không cần cài dữ liệu game."""
import tempfile
import unittest
from pathlib import Path

from sync_tianren_shxt import BOOK, patched, sync


class TianrenSyncTest(unittest.TestCase):
    def test_grant_tables_preserve_other_ids_and_are_idempotent(self):
        samples = {
            "script/global/skills_table.lua": (
                b"\xef\xbb\xbfif HaveMagic(715) <= 0 then AddMagic(715,20) end\r\n"
                b"[9] = {361,362,391,715},\r\nAddMagic(361,1)\r\n",
                b"\xef\xbb\xbf[9] = {361,362,391},\r\nAddMagic(361,1)\r\n",
            ),
            "script/gmscript.lua": (b"{710,20},\n{715,20},\n", b"{710,20},\n"),
            "script/global/general/lenhbaitanthu.lua": (
                b"tbSkill = {361, 362, 715},\n", b"tbSkill = {361, 362},\n"
            ),
            "script/global/gm/gmroleitem1.lua": (
                b"tbSkill = {361, 362, 715, 1075},\n", b"tbSkill = {361, 362, 1075},\n"
            ),
            "script/global/general/thunghiem/kynangmonphai.lua": (
                b"tbSkill12x={715},\n", b"tbSkill12x={},\n"
            ),
            "script/tagnewplayer/skillid.lua": (
                b"tianren = {\r\n{nID = 715}\r\n},\r\n", b"tianren = {\r\n},\r\n"
            ),
            "script/misc/daiyitoushi/toushi_head.lua": (
                b"[120] = {\n{715, 1}\n},\n", b"[120] = {\n},\n"
            ),
        }
        for relative, (original, expected) in samples.items():
            with self.subTest(relative=relative):
                self.assertEqual(patched(relative, original), expected)
                self.assertEqual(patched(relative, expected), expected)

    def test_original_parenthesized_grant_with_comment_keeps_following_code(self):
        original = (
            b"\tif (HaveMagic(715) <= 0) then AddMagic(715,20) end\t-- skill 120\r\n"
            b"\tAddMagic(361,1)\r\n"
        )
        self.assertEqual(
            patched("script/global/skills_table.lua", original), b"\tAddMagic(361,1)\r\n"
        )

    def test_book_guard_preserves_crlf_and_bom(self):
        original = b"\xef\xbb\xbf-- book\r\nfunction main(idxItem)\r\nend\r\n"
        updated = patched(BOOK, original)
        self.assertTrue(updated.startswith(b"\xef\xbb\xbf-- book\r\n"))
        self.assertIn(b"GetLastFactionNumber() == 7 then return 1 end\r\n", updated)
        self.assertNotIn(b"\n", updated.replace(b"\r\n", b""))
        self.assertEqual(patched(BOOK, updated), updated)

    def test_check_and_unknown_format_never_partially_write(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            table = root / "script/global/skills_table.lua"
            table.parent.mkdir(parents=True)
            original = b"[9] = {361,362,391,715},\n"
            table.write_bytes(original)
            self.assertEqual(sync(root, check=True), ["script/global/skills_table.lua"])
            self.assertEqual(table.read_bytes(), original)
            gm = root / "script/gmscript.lua"
            gm.write_bytes(b"UnknownGrant(715)\n")
            with self.assertRaises(ValueError):
                sync(root)
            self.assertEqual(table.read_bytes(), original)
            gm.unlink()
            sync(root)
            self.assertEqual(sync(root), [])

    def test_unknown_trailing_code_is_rejected_without_deleting_other_grants(self):
        samples = {
            "script/global/skills_table.lua":
                b"if HaveMagic(715) <= 0 then AddMagic(715,20) end; AddMagic(361,1)\n",
            "script/gmscript.lua": b"{715,20}, {361,20},\n",
            "script/tagnewplayer/skillid.lua": b"{nID = 715}, {nID = 361}\n",
            "script/misc/daiyitoushi/toushi_head.lua": b"{715, 1}, {361, 1}\n",
        }
        for relative, original in samples.items():
            with self.subTest(relative=relative), self.assertRaises(ValueError):
                patched(relative, original)

    def test_book_comment_or_misplaced_guard_is_not_an_entry_point(self):
        from sync_tianren_shxt import BOOK_GUARD
        for original in [
            b"-- function main(idxItem)\nfunction main(other)\nend\n",
            b"function other()\n" + BOOK_GUARD + b"end\nfunction main(idxItem)\nend\n",
        ]:
            with self.subTest(original=original), self.assertRaises(ValueError):
                patched(BOOK, original)

    def test_missing_runtime_data_fails_clearly(self):
        with tempfile.TemporaryDirectory() as temporary:
            with self.assertRaisesRegex(ValueError, "thiếu script/global/skills_table.lua"):
                sync(Path(temporary))


if __name__ == "__main__":
    unittest.main()
