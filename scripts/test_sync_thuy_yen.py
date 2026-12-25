"""Kiểm tra đồng bộ ReqLevel kỹ năng Thúy Yên theo client SHXT."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import sync_thuy_yen as sync


SKILL_IDS = {b"336", b"337", b"338"}
HEADER = b"SkillName\tSkillId\tReqLevel\tOther\r\n"


def skills_table(levels: dict[bytes, bytes]) -> bytes:
    rows = [HEADER]
    for skill_id in sorted(levels):
        rows.append(b"Skill " + skill_id + b"\t" + skill_id + b"\t" + levels[skill_id] + b"\tkeep\r\n")
    return b"".join(rows)


class ThuyYenSkillLevelTests(unittest.TestCase):
    def test_reads_client_levels_and_sets_server_levels_preserving_other_data(self):
        client = skills_table({skill_id: b"90" for skill_id in SKILL_IDS})
        server = skills_table({skill_id: b"90" for skill_id in SKILL_IDS})

        client_levels = sync.skill_required_levels(client, SKILL_IDS)
        patched = sync.set_skill_required_levels(server, {skill_id: b"80" for skill_id in client_levels})

        self.assertEqual(client_levels, {skill_id: b"90" for skill_id in SKILL_IDS})
        self.assertEqual(sync.skill_required_levels(patched, SKILL_IDS), {skill_id: b"80" for skill_id in SKILL_IDS})
        self.assertTrue(patched.startswith(HEADER))
        self.assertIn(b"\tkeep\r\n", patched)
        self.assertEqual(sync.set_skill_required_levels(patched, {skill_id: b"80" for skill_id in SKILL_IDS}), patched)

    def test_rejects_missing_or_duplicate_skill_rows(self):
        with self.assertRaisesRegex(sync.SyncError, "thiếu skill 338"):
            sync.skill_required_levels(skills_table({b"336": b"90", b"337": b"90"}), SKILL_IDS)

        duplicate = skills_table({skill_id: b"90" for skill_id in SKILL_IDS}) + b"Duplicate\t336\t90\tkeep\r\n"
        with self.assertRaisesRegex(sync.SyncError, "nhiều dòng cho skill 336"):
            sync.skill_required_levels(duplicate, SKILL_IDS)


if __name__ == "__main__":
    unittest.main()
