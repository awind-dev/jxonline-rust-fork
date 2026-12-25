#!/usr/bin/env python3
"""Bỏ skill 120/150 của sáu phái (#321), không sửa nhân vật đã lưu.

Chạy sau khi đồng bộ dữ liệu: python3 scripts/sync_six_sects_shxt.py data/server
Thêm --check để chỉ kiểm tra. Bản client SHXT sạch được giữ nguyên.
"""
from __future__ import annotations

import argparse
from pathlib import Path
import re

from sync_quest_data import SyncError, commit_files

SCRIPT = "script/global/skills_table.lua"
# function, faction, kỹ năng 9x, kỹ năng đời sau: đối chiếu client SHXT và
# đúng các dòng 120/150 trong bản mở rộng server; 630 của Côn Lôn được giữ.
SECTS = (
    ("sl", "shaolin", (318, 319, 321), (709, 1055, 1056, 1057)),
    ("tw", "tianwang", (322, 323, 325), (708, 1058, 1059, 1060)),
    ("tm", "tangmen", (302, 339, 342, 351), (710, 1069, 1070, 1071, 1110)),
    ("wu", "wudu", (353, 355, 390), (711, 1066, 1067)),
    ("gb", "gaibang", (357, 359), (714, 1073, 1074)),
    ("kl", "kunlun", (372, 375, 394), (717, 1080, 1081)),
)
# Chỉ đếm ngoặc trong mã Lua: bỏ qua chuỗi có escape, long string/comment
# (kể cả [=[...]=]) và comment một dòng. Không phụ thuộc mức thụt lề.
TABLE_TOKENS = re.compile(
    rb"(?P<long>(?:--)?\[(?P<eq>=*)\[).*?\](?P=eq)\]"
    rb"|--[^\r\n]*|\"(?:\\.|[^\"\\])*\"|'(?:\\.|[^'\\])*'|[{}]",
    re.S,
)


def patch_function(content: bytes, suffix: str, keep: tuple, remove: tuple) -> bytes:
    headers = list(re.finditer(
        rb"(?m)^function add_" + suffix.encode() + rb"\(lvl\)[^\r\n]*(?:\r?\n|$)", content,
    ))
    if len(headers) != 1:
        raise ValueError(f"Không tìm thấy duy nhất add_{suffix}(lvl); không ghi")
    header = headers[0]
    following = re.search(rb"(?m)^function[ \t]+", content[header.end():])
    end = header.end() + following.start() if following else len(content)
    body = content[header.start():end]
    for skill in remove:
        sid = str(skill).encode()
        condition = rb"HaveMagic\(" + sid + rb"\)[ \t]*<=[ \t]*0"
        # 1110 trong server dùng AddMagic(id) không có đối số level.
        level = rb"" if skill == 1110 else rb",[ \t]*20"
        line = (rb"(?m)^[ \t]*if[ \t]+(?:\(" + condition + rb"\)|" + condition
                + rb")[ \t]+then[ \t]+AddMagic\(" + sid + level
                + rb"\)[ \t]+end[ \t]*(?:--[^\r\n]*)?(?:\r?\n|$)")
        body = re.sub(line, b"", body)
        if re.search(rb"\b" + sid + rb"\b", body):
            raise ValueError(f"add_{suffix} còn skill {skill} ở dạng chưa kiểm tra; không ghi")
    for skill in keep:
        if not re.search(rb"AddMagic\(" + str(skill).encode() + rb"[,)]", body):
            raise ValueError(f"add_{suffix} thiếu skill SHXT {skill}; không ghi")
    return content[:header.start()] + body + content[end:]


def patch_support(content: bytes) -> bytes:
    headers = list(re.finditer(rb"(?m)^[ \t]*tbAllSkill[ \t]*=\s*\{", content))
    if not headers:
        if re.search(rb"\btbAllSkill\b", content):
            raise ValueError("Không nhận diện được khai báo tbAllSkill; không ghi")
        return content
    if len(headers) != 1:
        raise ValueError("Có nhiều bảng tbAllSkill; không ghi")
    header = headers[0]
    start = header.start()
    following = re.search(rb"(?m)^function[ \t]+", content[header.end():])
    limit = header.end() + following.start() if following else len(content)
    # Dừng đúng dấu đóng của tbAllSkill, không lấy nhánh cùng tên từ bảng
    # khác nằm trước hàm kế tiếp, kể cả khi dấu đóng thụt lề khác khai báo.
    depth = 1
    end = None
    for token in TABLE_TOKENS.finditer(content, header.end(), limit):
        if token[0] == b"{":
            depth += 1
        elif token[0] == b"}":
            depth -= 1
            if depth == 0:
                end = token.end()
                break
    if end is None:
        raise ValueError("Không nhận diện được dấu đóng tbAllSkill; không ghi")
    table = content[start:end]
    for _, faction, keep, remove in SECTS:
        blocks = list(re.finditer(
            rb"(?ms)^(?P<indent>[ \t]+)" + faction.encode()
            + rb"[ \t]*=[ \t]*\{.*?^(?P=indent)\},?[ \t]*(?:\r?\n|$)", table,
        ))
        if len(blocks) != 1:
            raise ValueError(f"Không tìm thấy duy nhất tbAllSkill.{faction}; không ghi")
        block = blocks[0]

        def row(match: re.Match[bytes]) -> bytes:
            cells = match[2].split(b",")
            if any(not cell.strip().isdigit() for cell in cells):
                raise ValueError(f"{faction}[9] không phải danh sách ID; không ghi")
            ids = {int(cell) for cell in cells}
            if ids not in (set(keep), set(keep) | {remove[0]}) or len(ids) != len(cells):
                raise ValueError(f"{faction}[9] có danh sách chưa kiểm tra; không ghi")
            return match[1] + b",".join(c for c in cells if int(c) != remove[0]) + match[3]

        updated, count = re.subn(rb"(\[9\][ \t]*=[ \t]*\{)([^{}\r\n]*)(\})", row, block[0])
        if count != 1 or any(re.search(rb"\b" + str(s).encode() + rb"\b", updated) for s in remove):
            raise ValueError(f"{faction} còn skill đời sau hoặc thiếu hàng 9; không ghi")
        table = table[:block.start()] + updated + table[block.end():]
    return content[:start] + table + content[end:]


def patched(content: bytes) -> bytes:
    bom = b"\xef\xbb\xbf" if content.startswith(b"\xef\xbb\xbf") else b""
    content = content.removeprefix(bom)
    for suffix, _, keep, remove in SECTS:
        content = patch_function(content, suffix, keep, remove)
    return bom + patch_support(content)


def sync(root: Path, check: bool = False) -> bool:
    path = root / SCRIPT
    original = path.read_bytes()
    updated = patched(original)  # Kiểm tra toàn bộ trước khi ghi.
    if updated != original and not check:
        commit_files({path: updated}, {path: original})
    return updated != original


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", nargs="?", type=Path, default=Path("data/server"))
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        changed = sync(args.root, args.check)
    except (OSError, ValueError, SyncError) as error:
        parser.exit(1, f"{error}\n")
    print(f"{int(changed)} file {'cần sửa' if args.check else 'đã sửa'}: {SCRIPT}")
    return int(changed and args.check)


if __name__ == "__main__":
    raise SystemExit(main())
