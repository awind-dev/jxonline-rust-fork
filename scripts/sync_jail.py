#!/usr/bin/env python3
"""Idempotent sync/cleanup script for Đại lao (map 208) and PK-wash Lua scripts.

Removes post-SHXT national war absolve logic (`NW_*` / `nationalwar/head.lua`)
from `data/server/script/global/洗pk的牢头.lua` and verifies that map 208 is
registered in `data/server/maps/WorldSet.ini`.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import sys
from pathlib import Path

MAP_ID = 208
MAP_REL = Path("maps/中原南区/大牢")
WOR_REL = Path("maps/中原南区/大牢.wor")
WORLDSET_REL = Path("maps/WorldSet.ini")
SCRIPT_FILES = (
    "script/global/洗pk的衙役.lua",
    "script/global/洗pk的牢头.lua",
    "script/global/洗pk计时器.lua",
)
JAILER_REL = Path("script/global/洗pk的牢头.lua")

_OLD_NW_BLOCK = re.compile(
    r"""\telse\t+-- 洗PK的\n"""
    r"""\t\t-- 天子系统：大赦天下\n"""
    r"""\t\tlocal absolve_time = NW_GetTask\(NW_TASKNO_ABSOLVE\)\n"""
    r"""\t\tlocal current_time = GetCurServerTime\(\)\n"""
    r"""\t\tif \(absolve_time ~= 0 and current_time < absolve_time \+ SECONDS_ONEHOUR\) then\n"""
    r"""\t\t\tSay\("Thiên tử nhân từ, đại xá thiên hạ\. Ngươi sau này đừng phạm tội nữa nha\.",\n"""
    r"""\t\t\t\t2,\n"""
    r"""\t\t\t\t"Trở về nhà/nw_absolve",\n"""
    r"""\t\t\t\t"Ta muốn ở lại tù/Cancel"\)\n"""
    r"""\t\telse\n"""
    r"""\t\t\tlocal n_timerid = GetTimerId\(\);\n"""
    r"""\t\t\tif \(n_timerid ~= 9\) then\n"""
    r"""\t\t\t\tSetTask\(96,100 \+ PK_value\);\n"""
    r"""\t\t\t\tSetTimer\(12 \* CTime \* FramePerSec, 9\)\n"""
    r"""\t\t\t\treturn\n"""
    r"""\t\t\tend\n"""
    r"""\t\t\tSay\("Đại ngục thiên lao, không được tùy ý đi lại! ",3,"Hỏi thời gian /ask_timer","Nộp tiền để tại ngoại/pay_money","Dạ! Dạ! Nếu vậy ta sẽ trở vào trong đó /no"\)\n"""
    r"""\t\tend\n""",
    re.MULTILINE,
)

_NEW_JAILER_BLOCK = (
    "\telse\t\t\t\t\t\t\t\t\t-- 洗PK的\n"
    "\t\tlocal n_timerid = GetTimerId();\n"
    "\t\tif (n_timerid ~= 9) then\n"
    "\t\t\tSetTask(96,100 + PK_value);\n"
    "\t\t\tSetTimer(12 * CTime * FramePerSec, 9)\n"
    "\t\t\treturn\n"
    "\t\tend\n"
    '\t\tSay("Đại ngục thiên lao, không được tùy ý đi lại! ",3,'
    '"Hỏi thời gian /ask_timer","Nộp tiền để tại ngoại/pay_money",'
    '"Dạ! Dạ! Nếu vậy ta sẽ trở vào trong đó /no")\n'
)

_OLD_NW_FUNC = re.compile(
    r"""-- 天子系统：大赦天下\nfunction nw_absolve\(\)\n\tSetPK\(0\)\n\tleave_prison\(\)\nend\n\n""",
    re.MULTILINE,
)


def strip_nationalwar_from_jailer(text: str) -> str:
    """Remove `nationalwar/head.lua` include and `NW_*` absolve path idempotently."""
    crlf = "\r\n" in text
    norm = text.replace("\r\n", "\n")
    norm = norm.replace('Include("\\\\script\\\\nationalwar\\\\head.lua")\n', "")
    norm = _OLD_NW_BLOCK.sub(_NEW_JAILER_BLOCK, norm)
    norm = _OLD_NW_FUNC.sub("", norm)
    return norm.replace("\n", "\r\n") if crlf else norm


def ensure_worldset_map(worldset_path: Path, map_id: int = MAP_ID) -> bool:
    """Ensure `World<N>=<map_id>` is present in WorldSet.ini. Returns True if modified."""
    raw = worldset_path.read_text(encoding="utf-8")
    if re.search(rf"^World\d+={map_id}\s*$", raw, re.MULTILINE):
        return False
    indices = [int(m.group(1)) for m in re.finditer(r"^World(\d+)=", raw, re.MULTILINE)]
    next_idx = (max(indices) + 1) if indices else 0
    sep = "\r\n" if "\r\n" in raw else "\n"
    updated = raw.rstrip("\r\n") + f"{sep}World{next_idx}={map_id}{sep}"
    worldset_path.write_text(updated, encoding="utf-8")
    return True


def copy_if_missing(src_root: Path | None, dst_root: Path, rel: Path | str) -> bool:
    dst = dst_root / rel
    if dst.exists():
        return False
    if src_root is None:
        raise FileNotFoundError(f"missing {dst} (provide --server-root or JX_SERVER_ROOT)")
    src = src_root / rel
    if not src.exists():
        raise FileNotFoundError(f"missing source {src}")
    dst.parent.mkdir(parents=True, exist_ok=True)
    if src.is_dir():
        shutil.copytree(src, dst)
    else:
        shutil.copy2(src, dst)
    return True


def sync(repo_root: Path, server_root: Path | None) -> list[str]:
    data_server = repo_root / "data/server"
    data_client = repo_root / "data/client"
    changed: list[str] = []

    for rel in (MAP_REL, WOR_REL, *SCRIPT_FILES):
        if copy_if_missing(server_root, data_server, rel):
            changed.append(f"copied data/server/{rel}")

    if not (data_client / MAP_REL).exists():
        raise FileNotFoundError(f"missing client map {data_client / MAP_REL}")

    if ensure_worldset_map(data_server / WORLDSET_REL, MAP_ID):
        changed.append(f"registered map {MAP_ID} in {WORLDSET_REL}")

    jailer_path = data_server / JAILER_REL
    old_text = jailer_path.read_text(encoding="utf-8")
    new_text = strip_nationalwar_from_jailer(old_text)
    if new_text != old_text:
        jailer_path.write_text(new_text, encoding="utf-8")
        changed.append(f"stripped NW_* from data/server/{JAILER_REL}")

    return changed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--repo-root",
        type=Path,
        default=Path(__file__).resolve().parent.parent,
    )
    parser.add_argument(
        "--server-root",
        type=Path,
        default=Path(os.environ["JX_SERVER_ROOT"]) if os.environ.get("JX_SERVER_ROOT") else None,
    )
    args = parser.parse_args()
    changed = sync(args.repo_root, args.server_root)
    if changed:
        for item in changed:
            print(item)
    else:
        print("already up to date")
    return 0


if __name__ == "__main__":
    sys.exit(main())
