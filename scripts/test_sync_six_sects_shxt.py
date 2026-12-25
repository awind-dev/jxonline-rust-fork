"""Kiểm tra bản vá #321 trên cả sáu phái, không cần dữ liệu cài sẵn."""
from pathlib import Path
import tempfile
import unittest

from sync_six_sects_shxt import SCRIPT, SECTS, patched, sync


def fixture(later=True, support=True):
    source = b"\xef\xbb\xbf-- metadata ngoai pham vi\n"
    for suffix, _, keep, remove in SECTS:
        source += f"function add_{suffix}(lvl)\n".encode()
        source += b"".join(f" AddMagic({s},20)\n".encode() for s in keep)
        if suffix == "kl":
            source += b" AddMagic(630)\n"
        if later:
            for skill in remove:
                args = str(skill) if skill == 1110 else f"{skill},20"
                source += f" if (HaveMagic({skill}) <= 0) then AddMagic({args}) end -- doi sau\n".encode()
        source += b"end\n"
    source += b"function add_cy(lvl)\n AddMagic(713,20)\nend\n"
    if support:
        source += b"tbAllSkill = {\n"
        for _, faction, keep, remove in SECTS:
            ids = keep + (remove[:1] if later else ())
            source += f"\t{faction} = {{\n\t\t[9] = {{{','.join(map(str, ids))}}},\n\t}},\n".encode()
        source += b"\tcuiyan = {\n\t\t[9] = {336,337,713},\n\t},\n}\n"
    return source + b"function unchanged()\n return 717\nend\n"


class SixSectsSyncTest(unittest.TestCase):
    def test_only_six_grants_and_support_rows_change(self):
        self.assertEqual(patched(fixture()), fixture(later=False))
        self.assertEqual(patched(fixture(later=False)), fixture(later=False))

    def test_clean_client_without_support_is_unchanged(self):
        self.assertEqual(patched(fixture(False, False)), fixture(False, False))

    def test_bom_crlf_and_other_metadata_preserved(self):
        self.assertEqual(patched(fixture().replace(b"\n", b"\r\n")),
                         fixture(False).replace(b"\n", b"\r\n"))

    def test_unknown_grant_in_each_function_rejected_without_partial_write(self):
        for _, _, _, remove in SECTS:
            skill = remove[0]
            before = fixture().replace(f"AddMagic({skill},20) end".encode(),
                                       f"AddMagic({skill},20) end; DoSomething()".encode())
            with self.subTest(skill=skill), tempfile.TemporaryDirectory() as directory:
                root = Path(directory)
                path = root / SCRIPT
                path.parent.mkdir(parents=True)
                path.write_bytes(before)
                with self.assertRaises(ValueError):
                    sync(root)
                self.assertEqual(path.read_bytes(), before)

    def test_unknown_missing_duplicate_or_non_numeric_support_skills_rejected(self):
        for _, _, keep, remove in SECTS:
            row = ','.join(map(str, keep + remove[:1])).encode()
            for replacement in [row + b",999", row + b",unknown", row + b"," + str(keep[0]).encode(),
                                ','.join(map(str, keep[1:])).encode()]:
                with self.subTest(row=row, replacement=replacement), self.assertRaises(ValueError):
                    patched(fixture().replace(row, replacement))

    def test_missing_duplicate_function_and_unknown_support_declaration_rejected(self):
        for source in [fixture().replace(b"function add_sl(lvl)", b"function other(lvl)"),
                       fixture() + b"function add_kl(lvl)\nend\n",
                       fixture().replace(b"tbAllSkill =", b"local tbAllSkill =")]:
            with self.subTest(source=source), self.assertRaises(ValueError):
                patched(source)

    def test_same_named_branches_in_another_table_are_untouched(self):
        other = b"other = {\n\tshaolin = {\n\t\t[9] = {318,319,321,709},\n\t},\n}\n"
        before = fixture().replace(b"function unchanged()", other + b"function unchanged()")
        after = fixture(False).replace(b"function unchanged()", other + b"function unchanged()")
        self.assertEqual(patched(before), after)

    def test_missing_branch_cannot_be_taken_from_another_table(self):
        other = b"other = {\n\tshaolin = {\n\t\t[9] = {318,319,321,709},\n\t},\n}\n"
        before = fixture().replace(b"\tshaolin = {", b"\tother_school = {")
        before = before.replace(b"function unchanged()", other + b"function unchanged()")
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / SCRIPT
            path.parent.mkdir(parents=True)
            path.write_bytes(before)
            with self.assertRaises(ValueError):
                sync(root)
            self.assertEqual(path.read_bytes(), before)

    def test_unknown_table_closing_is_rejected_without_writing(self):
        before = fixture().replace(b"\n}\nfunction unchanged()", b"\nfunction unchanged()")
        with self.assertRaisesRegex(ValueError, "dấu đóng tbAllSkill"):
            patched(before)

    def test_table_boundary_ignores_braces_in_strings_and_comments(self):
        metadata = (
            b'\tlabel = "escaped \\\" } {", -- }\n'
            b"\ttext = 'escaped \\\' } {',\n"
            b"\tlong = [==[ } { ]==],\n"
            b"\t--[=[ } { ]=]\n"
        )
        before = fixture().replace(b"tbAllSkill = {\n", b"tbAllSkill = {\n" + metadata)
        after = fixture(False).replace(b"tbAllSkill = {\n", b"tbAllSkill = {\n" + metadata)
        self.assertEqual(patched(before), after)

    def test_table_closing_indent_does_not_extend_into_another_table(self):
        other = b"other = {\n\tshaolin = {\n\t\t[9] = {318,319,321,709},\n\t},\n}\n"
        for indent in [b" ", b"\t", b""]:
            before = fixture().replace(b"\n}\nfunction unchanged()", b"\n" + indent + b"}\n" + other + b"function unchanged()")
            after = fixture(False).replace(b"\n}\nfunction unchanged()", b"\n" + indent + b"}\n" + other + b"function unchanged()")
            with self.subTest(indent=indent):
                self.assertEqual(patched(before), after)
                with self.assertRaises(ValueError):
                    patched(before.replace(b"\tshaolin = {", b"\tother_school = {", 1))

    def test_check_repeat_mode_and_role_untouched(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / SCRIPT
            path.parent.mkdir(parents=True)
            path.write_bytes(fixture())
            path.chmod(0o640)
            role = root / "role.dat"
            role.write_bytes(b"saved skills 708 709 717")
            self.assertTrue(sync(root, check=True))
            self.assertEqual(path.read_bytes(), fixture())
            self.assertTrue(sync(root))
            self.assertEqual(path.read_bytes(), fixture(False))
            self.assertEqual(path.stat().st_mode & 0o777, 0o640)
            self.assertEqual(role.read_bytes(), b"saved skills 708 709 717")
            self.assertFalse(sync(root))
            self.assertFalse(sync(root, check=True))

    def test_real_client_is_unchanged(self):
        path = Path(__file__).resolve().parents[1] / "data/client" / SCRIPT
        if not path.is_file():
            self.skipTest("Thiếu client SHXT")
        self.assertEqual(patched(path.read_bytes()), path.read_bytes())


if __name__ == "__main__":
    unittest.main()
