#!/usr/bin/env python3
"""Đồng bộ nền Đường Môn theo manifest; không ghi đè Lua đã vá."""
from pathlib import Path
from sync_quest_data import main

if __name__ == "__main__":
    raise SystemExit(main(Path(__file__).with_name("tangmen_data_manifest.json")))
