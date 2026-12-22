#!/usr/bin/env python3
"""Script 3: Copy Group C (server-only data) from JX 6.0 Bạch Kim into data/server/.

Usage:
    python3 scripts/sync_group_c.py <shxt_2006_client_dir> <jx60_server1_dir>

The 1st argument is accepted for a uniform CLI across sync_group_{a,b,c}.py.

Rules:
- Never overwrites Group A files (shared SHXT 2006 tables, script/npclevelscript/, script/skill/).
- Skips stub INI files ([Main] Count=N > 0 with zero [1]..[N] sections), e.g. boss droprates.
  If a non-stub file exists in data_bak/server/, preserves it instead.
- Skips post-SHXT / VNG script directories (keeps dailogsys/ and activitysys/ because core SHXT
  scripts like 巴陵县_杂货店老板对话.lua, station.lua, and tests rely on DailogClass / functionlib.lua).
- Decodes raw GBK Chinese filenames to UTF-8, lowercases all paths, and converts text files to UTF-8 BOM.
"""

from __future__ import annotations

import os
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import convert_data_utf8 as conv  # noqa: E402

GROUP_A_FILES = {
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
    "settings/item/magicscript.txt",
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
    "settings/vi_dict.tsv",
}

GROUP_A_PREFIXES = (
    "script/npclevelscript/",
    "script/skill/",
)

# Visual-only client tables no longer required by gameserver boot.rs
CLIENT_VISUAL_ONLY = {
    "settings/npcres/人物类型.txt",
    "settings/item/meleeres.txt",
    "settings/item/rangeres.txt",
    "settings/item/armorres.txt",
    "settings/item/helmres.txt",
    "settings/item/horseres.txt",
}

# Post-SHXT / VNG directories excluded from server data
EXCLUDED_PREFIXES = (
    "script/vng_event/",
    "script/vng_feature/",
    "script/vng_lib/",
    "script/updateconfig/",
    "script/update_feature/",
    "script/baoruongthanbi/",
    "script/bonus_onlinetime/",
    "script/bonusvlmc/",
    "script/traogiaithdnb/",
    "script/vlkh/",
    "script/vonghoa/",
    "script/task/150skilltask/",
    "script/task/metempsychosis/",
    "script/task/partner/",
    "script/event/leize_upplatina/",
    "settings/partner/",
    "settings/task/partner/",
)

JUNK_SUFFIXES = (".bak", ".old", ".extra", ".tmp", ".swp", "~", ".orig")

COUNT_RE = re.compile(r"^\s*Count\s*=\s*(\d+)", re.IGNORECASE | re.MULTILINE)
SECTION_NUM_RE = re.compile(r"^\s*\[\s*\d+\s*\]", re.MULTILINE)


def decode_rel(rel_str: str) -> str:
    raw = os.fsencode(rel_str)
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        return raw.decode("gbk", errors="replace")


def is_stub_ini(path: Path) -> bool:
    if path.suffix.lower() != ".ini":
        return False
    try:
        data = path.read_bytes()
    except OSError:
        return False
    if len(data) > 1024:
        return False
    text = data.decode("gbk", errors="ignore")
    if "[main]" not in text.lower():
        return False
    m = COUNT_RE.search(text)
    if not m:
        return False
    if int(m.group(1)) <= 0:
        return False
    return SECTION_NUM_RE.search(text) is None


def should_skip(rel_low: str) -> bool:
    if rel_low in GROUP_A_FILES or rel_low in CLIENT_VISUAL_ONLY:
        return True
    if rel_low.startswith(GROUP_A_PREFIXES) or rel_low.startswith(EXCLUDED_PREFIXES):
        return True
    return False


def strip_excluded_includes(server_root: Path) -> int:
    """Comment out Include(...) lines pointing to EXCLUDED_PREFIXES inside core scripts."""
    inc_re = re.compile(r'^(\s*Include\s*\(\s*["\']([^"\']+)["\']\s*\).*)$', re.IGNORECASE)
    patched = 0
    for p in (server_root / "script").rglob("*.lua"):
        try:
            text = p.read_text(encoding="utf-8-sig")
        except Exception:
            continue
        lines = text.splitlines(keepends=True)
        changed = False
        out: list[str] = []
        for line in lines:
            m = inc_re.match(line.rstrip("\r\n"))
            if m:
                norm = re.sub(r"[\\/]+", "/", m.group(2)).lstrip("/").lower()
                if norm.startswith(EXCLUDED_PREFIXES):
                    out.append(f"-- [stripped post-SHXT] {line}")
                    changed = True
                    continue
            out.append(line)
        if changed:
            p.write_bytes(b"\xef\xbb\xbf" + "".join(out).encode("utf-8"))
            patched += 1
    return patched


def main() -> int:
    if len(sys.argv) != 3:
        print(f"Usage: {sys.argv[0]} <shxt_2006_client_dir> <jx60_server1_dir>", file=sys.stderr)
        return 2

    jx60_dir = Path(sys.argv[2]).expanduser().resolve()
    if not jx60_dir.is_dir():
        print(f"error: JX 6.0 server1 dir not found: {jx60_dir}", file=sys.stderr)
        return 1

    data_server = ROOT / "data" / "server"
    bak_server = ROOT / "data_bak" / "server"
    data_server.mkdir(parents=True, exist_ok=True)

    copied = 0
    skipped_group_a = 0
    skipped_excluded = 0
    skipped_stubs = 0
    restored_from_bak = 0

    for top in ("settings", "script", "maps"):
        src_top = jx60_dir / top
        if not src_top.is_dir():
            continue
        for dp, _, fns in os.walk(src_top):
            for fn in fns:
                src = Path(dp) / fn
                rel_raw = os.path.relpath(src, jx60_dir)
                rel_low = decode_rel(rel_raw).replace("\\", "/").lower()

                if "\ufffd" in rel_low:
                    skipped_excluded += 1
                    continue
                if rel_low in GROUP_A_FILES or rel_low.startswith(GROUP_A_PREFIXES) or rel_low in CLIENT_VISUAL_ONLY:
                    skipped_group_a += 1
                    continue
                if rel_low.startswith(EXCLUDED_PREFIXES):
                    skipped_excluded += 1
                    continue
                if "/cvs/" in f"/{rel_low}" or rel_low.endswith(JUNK_SUFFIXES):
                    skipped_excluded += 1
                    continue

                dst = data_server / rel_low
                if is_stub_ini(src):
                    skipped_stubs += 1
                    bak = bak_server / rel_low
                    if bak.is_file() and not is_stub_ini(bak):
                        dst.parent.mkdir(parents=True, exist_ok=True)
                        shutil.copy2(bak, dst)
                        restored_from_bak += 1
                    continue

                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(src, dst)
                copied += 1

    # Preserve vi_dict.tsv and any missing non-excluded files from data_bak/server
    if bak_server.is_dir():
        vi = bak_server / "settings" / "vi_dict.tsv"
        if vi.is_file() and not (data_server / "settings" / "vi_dict.tsv").exists():
            (data_server / "settings").mkdir(parents=True, exist_ok=True)
            shutil.copy2(vi, data_server / "settings" / "vi_dict.tsv")

    # Convert settings/ and script/ text files to UTF-8 BOM
    for top in ("settings", "script"):
        dp = data_server / top
        if dp.is_dir():
            conv.convert_tree(dp, dry_run=False)

    patched = strip_excluded_includes(data_server)

    print(
        f"[group-c] copied={copied} skipped_group_a_or_visual={skipped_group_a} "
        f"skipped_excluded={skipped_excluded} skipped_stubs={skipped_stubs} "
        f"restored_non_stub_from_bak={restored_from_bak} stripped_include_files={patched}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
