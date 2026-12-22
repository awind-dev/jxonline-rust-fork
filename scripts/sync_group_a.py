#!/usr/bin/env python3
"""Script 1: Copy Group A (shared client+server data) from SHXT 2006 into data/client/ and data/server/.

Usage:
    python3 scripts/sync_group_a.py <shxt_2006_client_dir> <jx60_server1_dir>

The 2nd argument is accepted for a uniform CLI across sync_group_{a,b,c}.py.
"""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import convert_data_utf8 as conv  # noqa: E402

GROUP_A_FILES = [
    "settings/buysell.txt",
    "settings/goods.txt",
    "settings/maplist.ini",
    "settings/missles.txt",
    "settings/npcs.txt",
    "settings/obj/objdata.txt",
    "settings/skills.txt",
    "settings/npc/player/basevalue.ini",
    "settings/item/amulet.txt",
    "settings/item/armor.txt",
    "settings/item/belt.txt",
    "settings/item/boot.txt",
    "settings/item/cuff.txt",
    "settings/item/helm.txt",
    "settings/item/horse.txt",
    "settings/item/004/magicscript.txt",
    "settings/item/004/goldequip.txt",
    "settings/item/004/magicattrib_ge.txt",
    "settings/item/meleeweapon.txt",
    "settings/item/pendant.txt",
    "settings/item/potion.txt",
    "settings/item/questkey.txt",
    "settings/item/rangeweapon.txt",
    "settings/item/ring.txt",
    "settings/item/townportal.txt",
]

GROUP_A_DIRS = [
    "script/npclevelscript",
    "script/skill",
]


def run_pak_export(shxt_dir: Path, out_dir: Path) -> None:
    env = os.environ.copy()
    env["JX_GAME_ROOT"] = str(shxt_dir)
    env["JX_OUT_ROOT"] = str(out_dir)
    cmd = ["cargo", "run", "--release", "-p", "pak-export"]
    print(f"[group-a] running: {' '.join(cmd)} (JX_GAME_ROOT={shxt_dir})")
    subprocess.run(cmd, cwd=ROOT, env=env, check=True)


def copy_lower(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src, dst)


def find_case_insensitive(base: Path, rel: str) -> Path | None:
    cur = base
    for part in rel.split("/"):
        if not cur.is_dir():
            return None
        direct = cur / part
        if direct.exists():
            cur = direct
            continue
        match = next((p for p in cur.iterdir() if p.name.lower() == part.lower()), None)
        if match is None:
            return None
        cur = match
    return cur


def main() -> int:
    if len(sys.argv) != 3:
        print(f"Usage: {sys.argv[0]} <shxt_2006_client_dir> <jx60_server1_dir>", file=sys.stderr)
        return 2

    shxt_dir = Path(sys.argv[1]).expanduser().resolve()
    if not shxt_dir.is_dir():
        print(f"error: SHXT 2006 dir not found: {shxt_dir}", file=sys.stderr)
        return 1

    data_client = ROOT / "data" / "client"
    data_server = ROOT / "data" / "server"
    data_client.mkdir(parents=True, exist_ok=True)
    data_server.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="jx_group_a_") as tmp:
        tmp_path = Path(tmp)
        run_pak_export(shxt_dir, tmp_path)

        exp_client = tmp_path / "client"
        exp_server = tmp_path / "server"

        copied_files = 0
        missing: list[str] = []

        for rel in GROUP_A_FILES:
            src = find_case_insensitive(exp_client, rel) or find_case_insensitive(exp_server, rel)
            if src is None or not src.is_file():
                missing.append(rel)
                continue
            dst_rel = rel.lower()
            copy_lower(src, data_client / dst_rel)
            copy_lower(src, data_server / dst_rel)
            if dst_rel == "settings/item/004/magicscript.txt":
                copy_lower(src, data_client / "settings/item/magicscript.txt")
                copy_lower(src, data_server / "settings/item/magicscript.txt")
            copied_files += 1

        copied_dir_files = 0
        for rel_dir in GROUP_A_DIRS:
            src_dir = find_case_insensitive(exp_client, rel_dir) or find_case_insensitive(exp_server, rel_dir)
            if src_dir is None or not src_dir.is_dir():
                missing.append(rel_dir)
                continue
            for p in src_dir.rglob("*"):
                if not p.is_file():
                    continue
                sub_rel = p.relative_to(src_dir).as_posix().lower()
                dst_rel = f"{rel_dir.lower()}/{sub_rel}"
                copy_lower(p, data_client / dst_rel)
                copy_lower(p, data_server / dst_rel)
                copied_dir_files += 1

    # Convert copied Group A text files to UTF-8 BOM on both sides
    for side in (data_client, data_server):
        for sub in ("settings", "script/npclevelscript", "script/skill"):
            dp = side / sub
            if dp.is_dir():
                conv.convert_tree(dp, dry_run=False)

    print(f"[group-a] copied {copied_files} shared tables + {copied_dir_files} lua files to BOTH client & server")
    if missing:
        print(f"[group-a] WARN missing ({len(missing)}): {', '.join(missing)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
