#!/usr/bin/env python3
"""Bỏ kỹ năng Nga My sau SHXT khỏi skills_table.lua (task vuwa).

Chạy sau khi đồng bộ dữ liệu: python3 scripts/sync_emei_shxt.py [data/server]
Thêm --check để kiểm tra mà không ghi. Không sửa settings/ hoặc role đã lưu.
"""
from __future__ import annotations

import argparse
from pathlib import Path
import re

SCRIPT = "script/global/skills_table.lua"
LATER_SKILLS = (712, 1061, 1062, 1114)
LATER_ID = rb"\b(?:712|1061|1062|1114)\b"
LINE_END = rb"[ \t]*(?:--[^\r\n]*)?(?:\r?\n|$)"


def patch_add_em(content: bytes) -> bytes:
    headers = list(re.finditer(rb"(?m)^function add_em\(lvl\)[^\r\n]*(?:\r?\n|$)", content))
    if len(headers) != 1:
        raise ValueError("Không tìm thấy duy nhất hàm add_em(lvl); không ghi")
    start = headers[0].start()
    following = re.search(rb"(?m)^function[ \t]+", content[headers[0].end():])
    end = headers[0].end() + following.start() if following else len(content)
    body = content[start:end]
    for skill in LATER_SKILLS:
        sid = str(skill).encode("ascii")
        condition = rb"HaveMagic\(" + sid + rb"\)[ \t]*<=[ \t]*0"
        line = (
            rb"(?m)^[ \t]*if[ \t]+(?:\(" + condition + rb"\)|" + condition + rb")"
            rb"[ \t]+then[ \t]+AddMagic\(" + sid + rb",[ \t]*20\)[ \t]+end" + LINE_END
        )
        body = re.sub(line, b"", body)
    if re.search(LATER_ID, body):
        raise ValueError("add_em còn kỹ năng sau SHXT ở dạng chưa được kiểm tra; không ghi")
    for skill in (328, 380, 332):
        if not re.search(rb"AddMagic\(" + str(skill).encode("ascii") + rb"(?:[,\)])", body):
            raise ValueError(f"add_em thiếu nhánh cấp kỹ năng SHXT {skill}; không ghi")
    return content[:start] + body + content[end:]


def patch_support_list(content: bytes) -> bytes:
    # tbAllSkill là phần mở rộng server; bản client SHXT gốc không có bảng này.
    headers = list(re.finditer(rb"(?m)^[ \t]*tbAllSkill[ \t]*=\s*\{", content))
    if not headers:
        if re.search(rb"\btbAllSkill\b", content):
            raise ValueError("Có tham chiếu tbAllSkill nhưng không nhận diện được khai báo; không ghi")
        return content
    if len(headers) != 1:
        raise ValueError("Có nhiều bảng tbAllSkill; không ghi")
    start = headers[0].start()
    following = re.search(rb"(?m)^function[ \t]+", content[headers[0].end():])
    end = headers[0].end() + following.start() if following else len(content)
    table = content[start:end]
    blocks = list(re.finditer(
        rb"(?ms)^(?P<indent>[ \t]+)emei[ \t]*=[ \t]*\{.*?^(?P=indent)\},?[ \t]*(?:\r?\n|$)",
        table,
    ))
    if len(blocks) != 1:
        raise ValueError("Không tìm thấy duy nhất nhánh emei trong tbAllSkill; không ghi")
    block = blocks[0]
    row = re.compile(rb"(\[9\][ \t]*=[ \t]*\{)([^{}\r\n]*)(\})")

    def remove_712(match: re.Match[bytes]) -> bytes:
        cells = match[2].split(b",")
        if any(not cell.strip().isdigit() for cell in cells):
            raise ValueError("Danh sách emei[9] có dạng chưa được kiểm tra; không ghi")
        if {int(cell) for cell in cells} - {328, 380, 332, 712}:
            raise ValueError("Danh sách emei[9] có kỹ năng chưa được kiểm tra; không ghi")
        if not {328, 380, 332}.issubset({int(cell) for cell in cells}):
            raise ValueError("Danh sách emei[9] thiếu kỹ năng SHXT; không ghi")
        return match[1] + b",".join(cell for cell in cells if int(cell) != 712) + match[3]

    updated, count = row.subn(remove_712, block[0])
    if count != 1 or re.search(LATER_ID, updated):
        raise ValueError("Không xác định được danh sách emei[9] an toàn; không ghi")
    return content[:start] + table[:block.start()] + updated + table[block.end():] + content[end:]


def patched(content: bytes) -> bytes:
    bom = b"\xef\xbb\xbf" if content.startswith(b"\xef\xbb\xbf") else b""
    content = content.removeprefix(bom)
    return bom + patch_support_list(patch_add_em(content))


def sync(root: Path, check: bool = False) -> bool:
    path = root / SCRIPT
    original = path.read_bytes()
    updated = patched(original)
    changed = updated != original
    if changed and not check:
        path.write_bytes(updated)
    return changed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", nargs="?", type=Path, default=Path("data/server"))
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        changed = sync(args.root, args.check)
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")
    print(f"{int(changed)} file {'cần sửa' if args.check else 'đã sửa'}: {SCRIPT}")
    return int(args.check and changed)


if __name__ == "__main__":
    raise SystemExit(main())
