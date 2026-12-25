"""Kiểm chứng đồng bộ ReqLevel Thúy Yên 336/337/338 mà không cần dữ liệu game."""
from pathlib import Path
import tempfile
import unittest

from sync_thuy_yen_skills import REL_PATHS, patch_skills_txt, sync

BOM = b"\xef\xbb\xbf"
HEADER = b"SkillName\tProperty\tSkillId\tReqLevel\tExtra\r\n"
BEFORE = (
    BOM
    + HEADER
    + b"Other\tA\t335\t90\tfoo\r\n"
    + b"BingZong\tB\t336\t90\tbar\r\n"
    + b"BingXin\tC\t337\t90\tbaz\r\n"
    + b"FengXue\tD\t338\t90\tqux\r\n"
    + b"Next\tE\t339\t90\tend\r\n"
)
AFTER = (
    BOM
    + HEADER
    + b"Other\tA\t335\t90\tfoo\r\n"
    + b"BingZong\tB\t336\t80\tbar\r\n"
    + b"BingXin\tC\t337\t80\tbaz\r\n"
    + b"FengXue\tD\t338\t80\tqux\r\n"
    + b"Next\tE\t339\t90\tend\r\n"
)


class ThuyYenSkillsSyncTest(unittest.TestCase):
    def test_updates_only_336_337_338_and_is_idempotent(self):
        self.assertEqual(patch_skills_txt(BEFORE), AFTER)
        self.assertEqual(patch_skills_txt(AFTER), AFTER)

    def test_preserves_lf_without_bom(self):
        src = BEFORE.removeprefix(BOM).replace(b"\r\n", b"\n")
        want = AFTER.removeprefix(BOM).replace(b"\r\n", b"\n")
        self.assertEqual(patch_skills_txt(src), want)

    def test_rejects_unexpected_req_level(self):
        bad = BEFORE.replace(b"337\t90", b"337\t75")
        with self.assertRaises(ValueError):
            patch_skills_txt(bad)

    def test_rejects_missing_skill(self):
        bad = BEFORE.replace(b"FengXue\tD\t338\t90\tqux\r\n", b"")
        with self.assertRaises(ValueError):
            patch_skills_txt(bad)

    def test_sync_check_and_write_both_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for rel in REL_PATHS:
                p = root / rel
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_bytes(BEFORE)
            self.assertEqual(sync(root, check=True), list(REL_PATHS))
            self.assertEqual((root / REL_PATHS[0]).read_bytes(), BEFORE)
            self.assertEqual(sync(root), list(REL_PATHS))
            for rel in REL_PATHS:
                self.assertEqual((root / rel).read_bytes(), AFTER)
            self.assertEqual(sync(root), [])
            self.assertEqual(sync(root, check=True), [])


if __name__ == "__main__":
    unittest.main()
