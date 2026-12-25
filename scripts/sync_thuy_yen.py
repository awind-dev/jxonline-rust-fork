#!/usr/bin/env python3
"""Thêm map và script nhiệm vụ Thúy Yên vào data/ (data/ không nằm trong git).

Cách dùng:
    python3 scripts/sync_thuy_yen.py <thư mục SHXT 2006> <thư mục jxser_6_bachkim/server1>

Cần có sẵn data/client và data/server. Chạy lại nhiều lần vẫn an toàn: script đã có trong
data/ được giữ nguyên, WorldSet.ini chỉ thêm map còn thiếu.
"""

from __future__ import annotations

import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
import convert_data_utf8 as conv  # noqa: E402

BOM = b"\xef\xbb\xbf"
MAPS = [160, 161, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 230]

REGION = "script/西南南区"
SCRIPT_DIRS = [
    "大理府/大理府/trap",
    "大理府/大理府/obj",
    "大理府/恶霸家地道",
    "大理府/千寻塔一层",
    "大理府/千寻塔二层",
    "大理府/千寻塔三层",
    "大理府/大理街景",
    "点苍山/点苍山/trap",
    "点苍山/点苍山/obj",
    "点苍山/土匪迷宫",
    "点苍山/龙眼洞迷宫",
    "点苍山/凤眼洞迷宫",
    "点苍山/点苍山洞一层",
    "点苍山/点苍山洞二层",
    "点苍山/点苍山洞三层",
]

# Dẫn đến khu vực khác (Thiên Long Tự, hắc động Đại Lý, chỗ ở của Thương Lãng Khách).
SKIP = {
    "dali_heidong_trap.lua",
    "大理黑洞.lua",
    "signpost_totianlong.lua",
    "trap_totianlong.lua",
    "点苍山to沧浪客居所.lua",
}

SKILLS_TABLE = "script/global/skills_table.lua"
RECRUITER = "script/global/各派接引弟子/翠烟接引弟子.lua"


class SyncError(Exception):
    pass


def real_name(name: str) -> str:
    """Tên file GBK thô (Linux) hoặc UTF-8 -> tên Unicode."""
    raw = os.fsencode(name)
    try:
        return raw.decode("utf-8")
    except UnicodeDecodeError:
        return raw.decode("gbk", errors="replace")


def find(base: Path, rel: str) -> Path | None:
    """Tìm `rel` trong `base`, không phân biệt hoa thường."""
    cur = base
    for part in rel.split("/"):
        if not cur.is_dir():
            return None
        cur = next((p for p in cur.iterdir() if real_name(p.name).lower() == part.lower()), None)
        if cur is None:
            return None
    return cur


def need(base: Path, rel: str) -> Path:
    found = find(base, rel)
    if found is None:
        raise SyncError(f"không tìm thấy {rel} trong {base}")
    return found


def target(base: Path, rel: str) -> Path:
    """Đường dẫn để ghi: dùng lại tên thư mục đã có, phần còn thiếu viết thường."""
    cur = base
    for part in rel.split("/"):
        cur = find(cur, part) or cur / part.lower()
    return cur


def export_maps(shxt: Path, jx60: Path, maps: list[int], out: Path = ROOT / "data") -> None:
    env = os.environ | {
        "JX_OUT_ROOT": str(out),
        "JX_GAME_ROOT": str(shxt),
        "JX_SERVER_ROOT": str(jx60),
    }
    cmd = ["cargo", "run", "--release", "-p", "pak-export", "--", "map", *map(str, maps)]
    if subprocess.run(cmd, cwd=ROOT, env=env, check=False).returncode != 0:
        raise SyncError("pak-export không xuất được map")


def copy_scripts(server: Path, jx60: Path) -> tuple[int, int]:
    copied = kept = 0
    for rel_dir in SCRIPT_DIRS:
        src_dir = need(jx60, f"{REGION}/{rel_dir}")
        for src in sorted(src_dir.rglob("*")):
            name = "/".join(real_name(p) for p in src.relative_to(src_dir).parts)
            if not src.is_file() or not name.lower().endswith(".lua") or real_name(src.name).lower() in SKIP:
                continue
            dst = target(server, f"{REGION}/{rel_dir}/{name}")
            if dst.exists():
                kept += 1
                continue
            data, _ = conv.convert_bytes(src.read_bytes())
            dst.parent.mkdir(parents=True, exist_ok=True)
            dst.write_bytes(data if data.startswith(BOM) else BOM + data)
            copied += 1
    return copied, kept


def add_worlds(server: Path, maps: list[int]) -> int:
    path = need(server, "maps/worldset.ini")
    data = path.read_bytes()
    eol = b"\r\n" if b"\r\n" in data else b"\n"
    entries = [(int(k), int(v)) for k, v in re.findall(rb"(?mi)^World(\d+)\s*=\s*(\d+)", data)]
    missing = [m for m in maps if m not in {v for _, v in entries}]
    if not missing:
        return 0
    first = max(k for k, _ in entries) + 1
    last_line = list(re.finditer(rb"(?mi)^World\d+\s*=[^\r\n]*", data))[-1]
    lines = b"".join(eol + b"World%d=%d" % (first + i, m) for i, m in enumerate(missing))
    data = data[: last_line.end()] + lines + data[last_line.end() :]
    data, n = re.subn(rb"(?mi)^Count\s*=\s*\d+", b"Count=%d" % (first + len(missing)), data, count=1)
    if n != 1:
        raise SyncError(f"{path} không có dòng Count")
    path.write_bytes(data)
    return len(missing)


def edit_scripts(server: Path, shxt: Path) -> int:
    """Sửa tay theo bản 6.0: nhập môn chỉ cho skill cấp 10, thưởng 90 cho 336 và 337 cấp 1."""
    client_skills = need(shxt, "settings/skills.txt").read_bytes()
    client_levels = skill_required_levels(client_skills, {b"336", b"337", b"338"})
    if client_levels != {b"336": b"90", b"337": b"90", b"338": b"90"}:
        raise SyncError(f"{shxt}/settings/skills.txt: ReqLevel của skill 336, 337, 338 phải là 90")

    skills_path = need(server, "settings/skills.txt")
    skills_old = skills_path.read_bytes()
    skills_new = set_skill_required_levels(skills_old, {skill_id: b"80" for skill_id in client_levels})

    changed = 0

    path = need(server, SKILLS_TABLE)
    old = path.read_bytes()
    new = re.sub(rb"AddMagic\((336|337),\s*20\)", rb"AddMagic(\1,1)", old)
    # Skill sau SHXT chỉ bị bỏ trong khối của Thúy Yên, ngay sau dòng của 337.
    new = re.sub(
        rb"(AddMagic\(337,1\)[^\n]*\n)((?:[^\n]*AddMagic\((?:713|1063|1065),[^\n]*\n)+)", rb"\1", new
    )
    if b"AddMagic(336,1)" not in new or b"AddMagic(337,1)" not in new:
        raise SyncError(f"{path} khác bản đã biết: không thấy AddMagic của 336 và 337")
    if new != old:
        path.write_bytes(new)
        changed += 1

    path = need(server, RECRUITER)
    old = path.read_bytes()
    new = old.replace(b"add_cy(GetLevel())", b"add_cy(10)")
    if b"add_cy(10)" not in new:
        raise SyncError(f"{path} khác bản đã biết: không thấy add_cy")
    if new != old:
        path.write_bytes(new)
        changed += 1

    if skills_new != skills_old:
        skills_path.write_bytes(skills_new)
        changed += 1
    return changed


def skill_required_levels(data: bytes, skill_ids: set[bytes]) -> dict[bytes, bytes]:
    lines = data.splitlines()
    if not lines:
        raise SyncError("bảng Skills.txt trống")
    header = lines[0].lstrip(BOM).split(b"\t")
    try:
        skill_col = header.index(b"SkillId")
        req_level_col = header.index(b"ReqLevel")
    except ValueError as err:
        raise SyncError("bảng Skills.txt thiếu cột SkillId hoặc ReqLevel") from err

    levels = {}
    for line in lines[1:]:
        fields = line.split(b"\t")
        if len(fields) <= max(skill_col, req_level_col) or fields[skill_col] not in skill_ids:
            continue
        skill_id = fields[skill_col]
        if skill_id in levels:
            raise SyncError(f"bảng Skills.txt có nhiều dòng cho skill {skill_id.decode()}")
        levels[skill_id] = fields[req_level_col]
    missing = skill_ids - levels.keys()
    if missing:
        raise SyncError("bảng Skills.txt thiếu skill " + ", ".join(v.decode() for v in sorted(missing)))
    return levels


def set_skill_required_levels(data: bytes, levels: dict[bytes, bytes]) -> bytes:
    lines = data.splitlines(keepends=True)
    if not lines:
        raise SyncError("bảng Skills.txt trống")
    header = lines[0].lstrip(BOM).rstrip(b"\r\n").split(b"\t")
    try:
        skill_col = header.index(b"SkillId")
        req_level_col = header.index(b"ReqLevel")
    except ValueError as err:
        raise SyncError("bảng Skills.txt thiếu cột SkillId hoặc ReqLevel") from err
    found = set()
    for index in range(1, len(lines)):
        line = lines[index]
        ending = b"\r\n" if line.endswith(b"\r\n") else b"\n" if line.endswith(b"\n") else b""
        fields = line.removesuffix(ending).split(b"\t")
        if len(fields) <= max(skill_col, req_level_col) or fields[skill_col] not in levels:
            continue
        skill_id = fields[skill_col]
        if skill_id in found:
            raise SyncError(f"bảng Skills.txt có nhiều dòng cho skill {skill_id.decode()}")
        found.add(skill_id)
        fields[req_level_col] = levels[skill_id]
        lines[index] = b"\t".join(fields) + ending
    missing = levels.keys() - found
    if missing:
        raise SyncError("bảng Skills.txt thiếu skill " + ", ".join(v.decode() for v in sorted(missing)))
    return b"".join(lines)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    shxt, jx60 = (Path(a).expanduser().resolve() for a in sys.argv[1:])
    server = ROOT / "data" / "server"
    try:
        # Kiểm tra mọi nguồn trước khi ghi bất cứ thứ gì.
        for base in (shxt, jx60):
            need(base, "package.ini")
        for rel in ("maps/worldset.ini", "settings/maplist.ini", "settings/skills.txt", SKILLS_TABLE, RECRUITER):
            need(server, rel)
        for rel in SCRIPT_DIRS:
            need(jx60, f"{REGION}/{rel}")
        export_maps(shxt, jx60, MAPS)
        copied, kept = copy_scripts(server, jx60)
        edited = edit_scripts(server, shxt)
        # Bật map sau cùng: nếu có lỗi ở trên, server vẫn chạy với danh sách map cũ.
        added = add_worlds(server, MAPS)
    except SyncError as err:
        print(f"LỖI: {err}", file=sys.stderr)
        return 1
    print(f"Xong: thêm {added} map vào WorldSet.ini, {copied} script mới, {kept} script giữ nguyên, sửa {edited} script.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
