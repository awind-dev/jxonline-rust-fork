#!/usr/bin/env python3
"""Đồng bộ ReqLevel của kỹ năng Thúy Yên 336, 337, 338 (90 -> 80) trong settings/skills.txt.

Cách dùng:
    python3 scripts/sync_thuy_yen_skills.py [data]
    python3 scripts/sync_thuy_yen_skills.py --check [data]

Mặc định sửa cả `data/server/settings/skills.txt` và `data/client/settings/skills.txt`.
Giữ nguyên BOM, mã hóa, xuống dòng (CRLF/LF) và mọi dòng/cột khác. Chạy lại an toàn.
"""
from __future__ import annotations

import argparse
from pathlib import Path

TARGET_SKILLS = {b"336", b"337", b"338"}
TARGET_REQ_LEVEL = b"80"
ALLOWED_OLD_REQ_LEVELS = {b"80", b"90"}
REL_PATHS = (
    "server/settings/skills.txt",
    "client/settings/skills.txt",
)


def patch_skills_txt(content: bytes) -> bytes:
    bom = b"\xef\xbb\xbf" if content.startswith(b"\xef\xbb\xbf") else b""
    body = content.removeprefix(bom)
    lines = body.splitlines(keepends=True)
    if not lines:
        raise ValueError("skills.txt rỗng; không ghi")

    header_line = lines[0].rstrip(b"\r\n")
    headers = header_line.split(b"\t")
    try:
        idx_id = headers.index(b"SkillId")
        idx_req = headers.index(b"ReqLevel")
    except ValueError as err:
        raise ValueError(f"skills.txt thiếu cột SkillId hoặc ReqLevel: {err}") from err

    seen: set[bytes] = set()
    out: list[bytes] = [lines[0]]
    for line in lines[1:]:
        eol = line[len(line.rstrip(b"\r\n")) :]
        raw = line[: len(line) - len(eol)]
        cols = raw.split(b"\t")
        if len(cols) > max(idx_id, idx_req) and cols[idx_id] in TARGET_SKILLS:
            sid = cols[idx_id]
            seen.add(sid)
            cur = cols[idx_req]
            if cur not in ALLOWED_OLD_REQ_LEVELS:
                raise ValueError(
                    f"skill {sid.decode('ascii')} có ReqLevel bất thường ({cur!r}); không ghi"
                )
            cols[idx_req] = TARGET_REQ_LEVEL
            out.append(b"\t".join(cols) + eol)
        else:
            out.append(line)

    missing = sorted(s.decode("ascii") for s in (TARGET_SKILLS - seen))
    if missing:
        raise ValueError(f"skills.txt thiếu skill Thúy Yên: {', '.join(missing)}; không ghi")

    return bom + b"".join(out)


def sync(data_root: Path, check: bool = False) -> list[str]:
    updates: list[tuple[str, Path, bytes]] = []
    found = 0
    for rel in REL_PATHS:
        path = data_root / rel
        if not path.is_file():
            continue
        found += 1
        original = path.read_bytes()
        updated = patch_skills_txt(original)
        if updated != original:
            updates.append((rel, path, updated))

    if found == 0:
        raise ValueError(f"không tìm thấy settings/skills.txt nào trong {data_root}")

    if not check:
        for _, path, content in updates:
            path.write_bytes(content)

    return [rel for rel, _, _ in updates]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data_root", nargs="?", type=Path, default=Path("data"))
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        changes = sync(args.data_root, args.check)
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")
    for rel in changes:
        print(("Cần sửa: " if args.check else "Đã sửa: ") + rel)
    print(f"{len(changes)} file {'cần sửa' if args.check else 'đã sửa'}.")
    return int(args.check and bool(changes))


if __name__ == "__main__":
    raise SystemExit(main())
