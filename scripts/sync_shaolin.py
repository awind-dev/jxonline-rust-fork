#!/usr/bin/env python3
"""Đồng bộ nền Thiếu Lâm qua module kiểm tra dùng chung với Đường Môn."""
from pathlib import Path

import sync_quest_data as common

MANIFEST = Path(__file__).with_name("shaolin_data_manifest.json")


def main() -> int:
    return common.main(MANIFEST)


if __name__ == "__main__":
    raise SystemExit(main())
