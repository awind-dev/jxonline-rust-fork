#!/usr/bin/env python3
"""Thêm map và script nhiệm vụ Võ Đang vào data/ (data/ không nằm trong git).

Cách dùng:
    python3 scripts/sync_vo_dang.py <thư mục SHXT 2006> <thư mục jxser_6_bachkim/server1>

Cần có sẵn data/client và data/server. Chạy lại nhiều lần vẫn an toàn.

Khác với sync_thuy_yen.py, các script trong danh sách dưới đây bị GHI ĐÈ. Bản cũ trong data/
dùng số bước đời trước (24, 32, 62) và tên vật phẩm chữ Hán, nên không nối được với script
trong Võ Đang phái (20*256+40, vật phẩm theo ID).
"""

from __future__ import annotations

import re
import shutil
import sys
import tempfile
from pathlib import Path

from sync_thuy_yen import (
    BOM,
    ROOT,
    SKILLS_TABLE,
    SyncError,
    add_worlds,
    conv,
    export_maps,
    need,
    real_name,
    target,
)

# Phục Ngưu Sơn Tây, Thiên Tâm Động, chỗ ở của Chu Vân Tuyền.
NEW_MAPS = [41, 42, 232]
# Bản đang có thiếu Lý Thiên Mục (81) và Từ Trung Nguyên (85).
NPC_MAPS = {81: "maps/中原南区/武当派/武当派", 85: "maps/中原南区/武当派/十方殿"}

XIANGYANG = "script/中原南区/襄阳/襄阳"
SCRIPT_DIRS = [
    "script/中原南区/伏牛山",
    "script/中原北区/伏牛山",
    "script/中原南区/襄阳/襄阳城衙门秘道",
]
SCRIPT_FILES = [
    f"{XIANGYANG}/npc/襄阳_路人8邓家嫂子对话.lua",
    f"{XIANGYANG}/npc/襄阳_衙门卫兵1对话.lua",
    f"{XIANGYANG}/npc/襄阳_衙门卫兵2对话.lua",
    f"{XIANGYANG}/obj/wdobj09.lua",
    f"{XIANGYANG}/obj/wdobj10.lua",
    f"{XIANGYANG}/obj/wdobj11.lua",
]
# Bản 6.0 này đặt nội dung thoại của ba chủ tiệm Tương Dương ở chỗ khác.
PG_NPC = "script/global/pgaming/npc"
SHOPS = {
    f"{XIANGYANG}/npc/襄阳_杂货店老板对话.lua": f"{PG_NPC}/taphoa/thanhthi/tuongduong.lua",
    f"{XIANGYANG}/npc/襄阳_药店老板对话.lua": f"{PG_NPC}/hieuthuoc/thanhthi/tuongduong.lua",
    f"{XIANGYANG}/npc/襄阳_铁匠对话.lua": f"{PG_NPC}/thoren/thanhthi/tuongduong.lua",
}
# Cấu hình riêng của máy chủ đó. Thiếu file này thì mọi công tắc của nó là nil, tức là tắt.
SHOP_INCLUDE = re.compile(rb'(?mi)^[ \t]*Include\("\\\\script\\\\(?:config|global\\\\pgaming)\\\\[^\n]*\n')

RECRUITER = "script/global/各派接引弟子/武当接引弟子.lua"
ZHOU = "script/中原南区/武当派/武当派/npc/wdnpc06/wdnpc06.lua"


def write_script(dst: Path, raw: bytes) -> int:
    """Ghi bản UTF-8 có BOM. Trả về 1 nếu nội dung thay đổi."""
    data, _ = conv.convert_bytes(raw)
    data = data if data.startswith(BOM) else BOM + data
    if dst.exists() and dst.read_bytes() == data:
        return 0
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_bytes(data)
    return 1


def copy_scripts(server: Path, jx60: Path) -> int:
    changed = 0
    for rel_dir in SCRIPT_DIRS:
        src_dir = need(jx60, rel_dir)
        for src in sorted(src_dir.rglob("*")):
            if src.is_file() and src.name.lower().endswith(".lua"):
                name = "/".join(real_name(p) for p in src.relative_to(src_dir).parts)
                changed += write_script(target(server, f"{rel_dir}/{name}"), src.read_bytes())
    for rel in SCRIPT_FILES:
        changed += write_script(target(server, rel), need(jx60, rel).read_bytes())
    for rel, src in SHOPS.items():
        changed += write_script(target(server, rel), SHOP_INCLUDE.sub(b"", need(jx60, src).read_bytes()))
    return changed


def update_npcs(server: Path, shxt: Path, jx60: Path) -> int:
    """Lấy vị trí NPC (`*_Region_S.dat`) của NPC_MAPS từ bản 6.0. Không đụng tới phần địa hình."""
    changed = 0
    with tempfile.TemporaryDirectory(prefix="vo-dang-") as tmp:
        for side in ("server", "client"):
            (Path(tmp) / side / "settings").mkdir(parents=True)
            shutil.copy(need(server, "settings/maplist.ini"), Path(tmp) / side / "settings" / "MapList.ini")
        export_maps(shxt, jx60, list(NPC_MAPS), Path(tmp))
        for rel in NPC_MAPS.values():
            src_dir = need(Path(tmp) / "server", rel)
            for src in src_dir.rglob("*"):
                if not src.name.lower().endswith("_region_s.dat"):
                    continue
                dst = target(server, f"{rel}/{src.relative_to(src_dir).as_posix()}")
                if not dst.exists() or dst.read_bytes() != src.read_bytes():
                    dst.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy(src, dst)
                    changed += 1
    return changed


def edit(server: Path, rel: str, pattern: bytes, repl: bytes, done: bytes) -> int:
    """Sửa một chỗ. `done` là đoạn phải có sau khi sửa."""
    path = need(server, rel)
    old = path.read_bytes()
    new = re.sub(pattern, repl, old)
    if done not in new:
        raise SyncError(f"{path} khác bản đã biết: không thấy {done.decode()}")
    if new == old:
        return 0
    path.write_bytes(new)
    return 1


def edit_scripts(server: Path) -> int:
    # Nhập môn chỉ cho skill cấp 10, như bản 6.0.
    n = edit(server, RECRUITER, rb"add_wd\(GetLevel\(\)\)", b"add_wd(10)", b"add_wd(10)")
    # Thưởng 90 là 365 và 368 cấp 1. Bỏ skill sau SHXT (716, 1078, 1079) trong khối của Võ Đang.
    n += edit(server, SKILLS_TABLE, rb"AddMagic\((365|368),\s*20\)", rb"AddMagic(\1,1)", b"AddMagic(368,1)")
    n += edit(
        server,
        SKILLS_TABLE,
        rb"(AddMagic\(368,1\)[^\n]*\n)((?:[^\n]*AddMagic\((?:716|1078|1079),[^\n]*\n)+)",
        rb"\1",
        b"AddMagic(365,1)",
    )
    # Bỏ lựa chọn "Nhiệm vụ kỹ năng cấp 150" của Chu Vân Tuyền.
    n += edit(server, ZHOU, rb"[^\n]*AddOptEntry\([^\n]*dailog150skill\)[^\n]*\n", b"", b"org_dailog)")
    return n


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
        for rel in ("maps/worldset.ini", "settings/maplist.ini", SKILLS_TABLE, RECRUITER, ZHOU, *NPC_MAPS.values()):
            need(server, rel)
        for rel in (*SCRIPT_DIRS, *SCRIPT_FILES, *SHOPS.values()):
            need(jx60, rel)
        export_maps(shxt, jx60, NEW_MAPS)
        regions = update_npcs(server, shxt, jx60)
        copied = copy_scripts(server, jx60)
        edited = edit_scripts(server)
        # Bật map sau cùng: nếu có lỗi ở trên, server vẫn chạy với danh sách map cũ.
        added = add_worlds(server, NEW_MAPS)
    except SyncError as err:
        print(f"LỖI: {err}", file=sys.stderr)
        return 1
    print(
        f"Xong: thêm {added} map vào WorldSet.ini, cập nhật {regions} vùng NPC, "
        f"{copied} script, sửa {edited} chỗ trong script có sẵn."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
