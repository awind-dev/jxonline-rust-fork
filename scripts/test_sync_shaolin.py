"""Wrapper Thiếu Lâm dùng cùng module, không có bản sao bộ đồng bộ."""
import json
import unittest
from unittest.mock import patch

import sync_quest_data
import sync_shaolin


class ShaolinWrapperTests(unittest.TestCase):
    def test_wrapper_passes_shaolin_manifest_to_common_module(self):
        with patch.object(sync_quest_data, "main", return_value=7) as run:
            self.assertEqual(sync_shaolin.main(), 7)
        run.assert_called_once_with(sync_shaolin.MANIFEST)

    def test_shaolin_manifest_keeps_original_scope(self):
        manifest = json.loads(sync_shaolin.MANIFEST.read_text())
        self.assertIn("4", manifest["maps"])
        self.assertNotIn("22", manifest["maps"])
        self.assertEqual(len(manifest["scripts"]), len(set(manifest["scripts"])))


if __name__ == "__main__":
    unittest.main()
