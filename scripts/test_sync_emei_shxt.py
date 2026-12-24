"""Kiểm chứng đồng bộ vuwa mà không cần cài dữ liệu game."""
from pathlib import Path
import tempfile
import unittest

from sync_emei_shxt import LATER_SKILLS, SCRIPT, patched, sync


GRANTS = b"".join(
    f"\tif (HaveMagic({skill}) <= 0) then AddMagic({skill},20) end\t-- skill doi sau\n".encode()
    for skill in LATER_SKILLS
)
BEFORE = (
    b"\xef\xbb\xbf-- header\nfunction add_wu(lvl)\n AddMagic(711,20)\nend\n"
    b"function add_em(lvl)\n"
    b" AddMagic(328,20)\n AddMagic(380,20)\n AddMagic(332)\n" + GRANTS + b"end\n"
    b"function add_cy(lvl)\n AddMagic(713,20)\nend\n"
    b"tbAllSkill = {\n\twudu = {\n\t\t[9] = {353,355,390,711},\n\t},\n"
    b"\temei = {\n\t\t[9] = {328,332,380,712},\n\t},\n"
    b"\tcuiyan = {\n\t\t[9] = {336,337,713},\n\t},\n}\n"
)
AFTER = BEFORE.replace(GRANTS, b"").replace(b"{328,332,380,712}", b"{328,332,380}")


class EmeiSyncTest(unittest.TestCase):
    def test_only_emei_grants_and_support_list_change(self):
        self.assertEqual(patched(BEFORE), AFTER)
        self.assertEqual(patched(AFTER), AFTER)
        self.assertIn(b"AddMagic(711,20)", patched(BEFORE))
        self.assertIn(b"{336,337,713}", patched(BEFORE))

    def test_bom_crlf_and_outside_metadata_are_preserved(self):
        source = BEFORE.replace(b"\n", b"\r\n") + b"other_metadata = {712, 1061, 1062, 1114}\r\n"
        expected = AFTER.replace(b"\n", b"\r\n") + b"other_metadata = {712, 1061, 1062, 1114}\r\n"
        self.assertEqual(patched(source), expected)

    def test_existing_shxt_script_without_support_table_is_unchanged(self):
        source = (
            b"function add_em(lvl)\n AddMagic(328,1)\n AddMagic(380,1)\n"
            b" if GetTaskTemp(20) == 332 then AddMagic(332) end\nend\n"
            b"function add_cy(lvl)\nend\n"
        )
        self.assertEqual(patched(source), source)

    def test_other_code_on_grant_line_is_rejected_without_writing(self):
        source = BEFORE.replace(
            b"AddMagic(712,20) end\t-- skill doi sau",
            b"AddMagic(712,20) end; AddMagic(328,1)",
        )
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            path = root / SCRIPT
            path.parent.mkdir(parents=True)
            path.write_bytes(source)
            with self.assertRaises(ValueError):
                sync(root)
            self.assertEqual(path.read_bytes(), source)

    def test_unknown_support_list_is_rejected_without_writing(self):
        for row in [b"{328,332,380,712,999}", b"{328,332,712}", b"{328,332,380,unknown}"]:
            source = BEFORE.replace(b"{328,332,380,712}", row)
            with self.subTest(row=row), self.assertRaises(ValueError):
                patched(source)

    def test_indented_or_wrapped_support_header_is_patched(self):
        for header in [b"  tbAllSkill = {", b"tbAllSkill =\n{"]:
            source = BEFORE.replace(b"tbAllSkill = {", header)
            expected = AFTER.replace(b"tbAllSkill = {", header)
            with self.subTest(header=header):
                self.assertEqual(patched(source), expected)
                self.assertEqual(patched(expected), expected)

    def test_unrecognized_support_declaration_does_not_partially_write(self):
        source = BEFORE.replace(b"tbAllSkill = {", b"local tbAllSkill = {")
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            path = root / SCRIPT
            path.parent.mkdir(parents=True)
            path.write_bytes(source)
            with self.assertRaises(ValueError):
                sync(root)
            self.assertEqual(path.read_bytes(), source)

    def test_check_and_repeated_sync(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            path = root / SCRIPT
            path.parent.mkdir(parents=True)
            path.write_bytes(BEFORE)
            self.assertTrue(sync(root, check=True))
            self.assertEqual(path.read_bytes(), BEFORE)
            self.assertTrue(sync(root))
            self.assertEqual(path.read_bytes(), AFTER)
            self.assertFalse(sync(root))
            self.assertFalse(sync(root, check=True))

    def test_missing_or_ambiguous_add_em_is_rejected(self):
        for source in [b"function unrelated()\nend\n", BEFORE + b"function add_em(lvl)\nend\n"]:
            with self.subTest(source=source), self.assertRaises(ValueError):
                patched(source)

    def test_real_shxt_client_script_is_unchanged(self):
        path = Path(__file__).resolve().parents[1] / "data/client" / SCRIPT
        if not path.is_file():
            self.skipTest("Thiếu dữ liệu client SHXT")
        source = path.read_bytes()
        self.assertEqual(patched(source), source)


if __name__ == "__main__":
    unittest.main()
