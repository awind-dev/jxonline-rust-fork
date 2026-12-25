#!/usr/bin/env python3
"""Đồng bộ script/global/teamhead.lua (ưu tiên client SHXT, fallback server 6.0)."""
from pathlib import Path
from sync_quest_data import main

if __name__ == "__main__":
    raise SystemExit(main(Path(__file__).with_name("teamhead_data_manifest.json")))
