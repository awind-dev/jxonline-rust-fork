#!/usr/bin/env python3
"""Script 2: Copy Group B (client-only assets) from SHXT 2006 into data/client/.

Usage:
    python3 scripts/sync_group_b.py <shxt_2006_client_dir> <jx60_server1_dir>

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

PAK_SUBCOMMANDS = ["", "client", "spr", "audio", "minimap", "login", "ui", "ground", "npc", "player"]

# Preserved from data_bak/client/ if absent after pak-export (repo-managed, local runtime, or
# large SHXT 2006 bulk assets already unpacked by earlier passes such as maps/ & 游戏资源/).
BACKUP_PRESERVE = [
    "settings/vi_dict.tsv",
    "cursors",
    "skill_binds",
    "font",
    "maps",
    "spr",
    "sound",
    "ui",
    "游戏资源",
]


def run_pak_export(shxt_dir: Path, out_dir: Path, subcmd: str) -> None:
    env = os.environ.copy()
    env["JX_GAME_ROOT"] = str(shxt_dir)
    env["JX_OUT_ROOT"] = str(out_dir)
    cmd = ["cargo", "run", "--release", "-p", "pak-export"]
    if subcmd:
        cmd.append(subcmd)
    label = subcmd or "default"
    print(f"[group-b] pak-export {label} ...")
    res = subprocess.run(cmd, cwd=ROOT, env=env, check=False)
    if res.returncode != 0:
        print(f"[group-b] WARN pak-export {label} exited {res.returncode} (continuing)")


def copy_tree_lower(src: Path, dst: Path) -> int:
    count = 0
    for p in src.rglob("*"):
        if not p.is_file():
            continue
        rel = p.relative_to(src).as_posix().lower()
        target = dst / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(p, target)
        count += 1
    return count


def main() -> int:
    if len(sys.argv) != 3:
        print(f"Usage: {sys.argv[0]} <shxt_2006_client_dir> <jx60_server1_dir>", file=sys.stderr)
        return 2

    shxt_dir = Path(sys.argv[1]).expanduser().resolve()
    if not shxt_dir.is_dir():
        print(f"error: SHXT 2006 dir not found: {shxt_dir}", file=sys.stderr)
        return 1

    data_client = ROOT / "data" / "client"
    data_client.mkdir(parents=True, exist_ok=True)

    with tempfile.TemporaryDirectory(prefix="jx_group_b_") as tmp:
        tmp_path = Path(tmp)
        for sub in PAK_SUBCOMMANDS:
            run_pak_export(shxt_dir, tmp_path, sub)

        exp_client = tmp_path / "client"
        copied = copy_tree_lower(exp_client, data_client) if exp_client.is_dir() else 0

    # Copy Music/*.mp3 directly from SHXT 2006 if present
    music_src = shxt_dir / "Music"
    if not music_src.is_dir():
        music_src = shxt_dir / "music"
    music_copied = 0
    if music_src.is_dir():
        music_copied = copy_tree_lower(music_src, data_client / "music")

    # Preserve vi_dict.tsv, cursors, skill_binds, font from data_bak/client if missing
    bak_client = ROOT / "data_bak" / "client"
    preserved = 0
    if bak_client.is_dir():
        for rel in BACKUP_PRESERVE:
            src = bak_client / rel
            dst = data_client / rel
            if not src.exists():
                continue
            if src.is_file() and not dst.exists():
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(src, dst)
                preserved += 1
            elif src.is_dir():
                for p in src.rglob("*"):
                    if not p.is_file():
                        continue
                    sub_rel = p.relative_to(src).as_posix().lower()
                    target = dst / sub_rel
                    if not target.exists():
                        target.parent.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(p, target)
                        preserved += 1

    # Convert exported text files to UTF-8 BOM
    for sub in ("settings", "script", "ui", "maps"):
        dp = data_client / sub
        if dp.is_dir():
            conv.convert_tree(dp, dry_run=False)

    print(f"[group-b] copied {copied} pak files + {music_copied} music files + {preserved} preserved backup files -> {data_client}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
