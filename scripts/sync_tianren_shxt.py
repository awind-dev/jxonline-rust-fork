#!/usr/bin/env python3
"""Loại 715 khỏi các đường cấp kỹ năng Thiên Nhẫn trong dữ liệu runtime.

Chạy sau khi đồng bộ dữ liệu: python3 scripts/sync_tianren_shxt.py [data/server]
Thêm --check để kiểm tra mà không ghi. Không sửa bảng định nghĩa settings/.
"""
from __future__ import annotations

import argparse
from pathlib import Path
import re

# Chỉ sửa các danh sách cấp kỹ năng đã kiểm tra; không thay mọi số 715
# vì cùng mã này còn được dùng cho NPC và vật phẩm.
LINE_END = rb"[ \t]*(?:--[^\r\n]*)?(?:\r?\n|$)"
GRANT_CONDITION = (
    rb"(?:\(HaveMagic\(715\)[ \t]*<=[ \t]*0\)|HaveMagic\(715\)[ \t]*<=[ \t]*0)"
)
PATCHES = {
    "script/global/skills_table.lua": [
        (
            rb"(?m)^[ \t]*if[ \t]+" + GRANT_CONDITION
            + rb"[ \t]+then[ \t]+AddMagic\(715,[ \t]*20\)[ \t]+end" + LINE_END,
            b"",
        ),
        (rb"(\[9\]\s*=\s*\{361,362,391),715(\})", rb"\1\2"),
    ],
    "script/gmscript.lua": [
        (rb"(?m)^[ \t]*\{715,[ \t]*20\}," + LINE_END, b""),
    ],
    "script/global/general/lenhbaitanthu.lua": [
        (rb"(tbSkill\s*=\s*\{361,\s*362),\s*715(\})", rb"\1\2"),
    ],
    "script/global/gm/gmroleitem1.lua": [
        (rb"(tbSkill\s*=\s*\{361,\s*362),\s*715(,)", rb"\1\2"),
    ],
    "script/global/general/thunghiem/kynangmonphai.lua": [
        (rb"(tbSkill12x\s*=\s*\{)715(\})", rb"\1\2"),
    ],
    "script/tagnewplayer/skillid.lua": [
        (rb"(?m)^[ \t]*\{nID[ \t]*=[ \t]*715\}" + LINE_END, b""),
    ],
    "script/misc/daiyitoushi/toushi_head.lua": [
        (rb"(?m)^[ \t]*\{715,[ \t]*1\}" + LINE_END, b""),
    ],
}
BOOK = "script/task/lv120skill/item/lv120skillbook.lua"
BOOK_GUARD = (
    b"\t-- SHXT u33b: khong cap ky nang 120 cho Thien Nhan.\n"
    b"\tif GetLastFactionNumber() == 7 then return 1 end\n"
)


def patched(relative: str, content: bytes) -> bytes:
    """Giữ nguyên BOM, mã hóa, xuống dòng và mọi phần ngoài vị trí cần sửa."""
    bom = b"\xef\xbb\xbf" if content.startswith(b"\xef\xbb\xbf") else b""
    content = content.removeprefix(bom)
    result = content
    for pattern, replacement in PATCHES.get(relative, []):
        result = re.sub(pattern, replacement, result)
    if relative in PATCHES and re.search(rb"\b715\b", result):
        raise ValueError(f"{relative}: còn 715 ở dạng chưa được kiểm tra; không ghi")
    if relative == BOOK:
        newline = b"\r\n" if b"\r\n" in content else b"\n"
        guard = BOOK_GUARD.replace(b"\n", newline)
        entries = list(re.finditer(rb"(?m)^[ \t]*function main\(idxItem\)[ \t]*\r?\n", content))
        if len(entries) != 1:
            raise ValueError(f"{relative}: không tìm thấy duy nhất main(idxItem); không ghi")
        entry_end = entries[0].end()
        if not content[entry_end:].startswith(guard):
            if guard in content:
                raise ValueError(f"{relative}: guard nằm ngoài đầu main(idxItem); không ghi")
            result = content[:entry_end] + guard + content[entry_end:]
    return bom + result


def sync(root: Path, check: bool = False) -> list[str]:
    if not (root / "script/global/skills_table.lua").is_file():
        raise ValueError(f"{root}: thiếu script/global/skills_table.lua")
    changes = []
    for relative in [*PATCHES, BOOK]:
        path = root / relative
        if not path.is_file():
            continue  # Bản SHXT có thể không có các script đời sau này.
        original = path.read_bytes()
        updated = patched(relative, original)
        if updated != original:
            changes.append((relative, path, updated))
    # Kiểm tra toàn bộ trước khi ghi để không sửa dở khi gặp bản chưa biết.
    if not check:
        for _, path, content in changes:
            path.write_bytes(content)
    return [relative for relative, _, _ in changes]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", nargs="?", type=Path, default=Path("data/server"))
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    try:
        changes = sync(args.root, args.check)
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")
    for relative in changes:
        print(("Cần sửa: " if args.check else "Đã sửa: ") + relative)
    print(f"{len(changes)} file {'cần sửa' if args.check else 'đã sửa'}.")
    return int(args.check and bool(changes))


if __name__ == "__main__":
    raise SystemExit(main())
