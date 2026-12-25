"""Kiểm tra đồng bộ chạy lại được cho script/global/teamhead.lua (#361)."""
import json
from pathlib import Path
import tempfile
import unittest

import sync_quest_data as sync

TEAMHEAD_SAMPLE = (
    "-- teamhead.lua\n"
    "function OtherPlayer(Player1Index, Fun, param1, param2)\n"
    "\tOldPlayer = PlayerIndex\n"
    "\tPlayerIndex = Player1Index\n"
    "\tResult = Fun(param1, param2)\n"
    "\tPlayerIndex = OldPlayer\n"
    "\treturn Result\n"
    "end\n"
)


class TeamheadSyncTests(unittest.TestCase):
    def test_syncs_teamhead_from_server_when_client_lacks_it_and_is_idempotent(self):
        manifest = json.loads(
            Path(__file__).with_name("teamhead_data_manifest.json").read_text(encoding="utf-8")
        )
        self.assertEqual(manifest["scripts"], ["script/global/teamhead.lua"])
        self.assertEqual(manifest["maps"], {})

        with tempfile.TemporaryDirectory() as tmp:
            client, server, out = (Path(tmp) / p for p in ("client", "server", "out"))
            client.mkdir(parents=True, exist_ok=True)
            src = server / "script/global/teamhead.lua"
            src.parent.mkdir(parents=True, exist_ok=True)
            # GBK comment to verify UTF-8 BOM conversion on sync.
            gbk_bytes = (
                "-- teamhead.lua ".encode("ascii")
                + "队伍定义的头文件\n".encode("gbk")
                + TEAMHEAD_SAMPLE.encode("ascii")
            )
            src.write_bytes(gbk_bytes)

            writes, report = sync.plan(client, server, out, manifest)
            self.assertEqual(report["missing_includes"], [])
            self.assertEqual(len(writes), 1)
            self.assertEqual(report["files"][0]["source"], "server 6.0: client thiếu")

            sync.commit_files(writes)
            dest = out / "server/script/global/teamhead.lua"
            self.assertTrue(dest.is_file())
            raw = dest.read_bytes()
            self.assertTrue(raw.startswith(sync.BOM))
            self.assertIn("function OtherPlayer", raw.decode("utf-8-sig"))

            # Idempotent: running again writes nothing and preserves existing file.
            writes2, report2 = sync.plan(client, server, out, manifest)
            self.assertEqual(writes2, {})
            self.assertEqual(report2["files"][0]["source"], "giữ nguyên đích")


if __name__ == "__main__":
    unittest.main()
