#!/usr/bin/env python3
"""Khôi phục phòng môn phái và hai tên vật phẩm của issue #394.

Nguồn là cây client/server đã giải nén. Mặc định cần đủ tám phòng; --maps
chỉ áp dụng tập ID được chọn rõ ràng, không coi các phòng khác đã hoàn tất.
"""
import argparse
import json
from pathlib import Path

import sync_quest_data as common

MANIFEST = Path(__file__).with_name("sect_room_manifest.json")
NAMES = {b"429": ('"V驍 '.encode(), '"Vũ”'.encode()),
         b"432": ('"T瓟 '.encode(), '"Tư”'.encode())}
QUEST_COLUMNS = tuple(name.encode() for name in
                      ("名称", "道具种类", "具体类别", "动画文件名", "对应物件索引",
                       "宽度", "高度", "说明文字", "详细类别"))


def fix_names(raw: bytes) -> bytes:
    lines = raw.splitlines(keepends=True)
    if not lines or tuple(lines[0].removeprefix(common.BOM).rstrip(b"\r\n").split(b"\t")) != QUEST_COLUMNS:
        raise common.SyncError("questkey.txt: header không đúng bảng UTF-8 chín cột đã đối chiếu")
    counts = {key: 0 for key in NAMES}
    result = []
    for line in lines:
        fields = line.split(b"\t")
        if len(fields) > 2 and fields[1] == b"4" and fields[2] in NAMES:
            if len(fields) != len(QUEST_COLUMNS):
                raise common.SyncError(f"questkey.txt: dòng 4/{fields[2].decode()} thiếu/thừa cột")
            key = fields[2]
            counts[key] += 1
            original, wanted = NAMES[key]
            if fields[0] not in (original, wanted):
                raise common.SyncError(f"Tên vật phẩm 4/{key.decode()} khác nguồn đã đối chiếu")
            fields[0] = wanted
            line = b"\t".join(fields)
        result.append(line)
    if any(count != 1 for count in counts.values()):
        raise common.SyncError("questkey.txt: thiếu/trùng dòng 4/429 hoặc 4/432")
    return b"".join(result)


def main():
    manifest = json.loads(MANIFEST.read_text())
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client", type=Path)
    parser.add_argument("server", type=Path)
    parser.add_argument("--output", type=Path, default=Path("data"))
    parser.add_argument("--maps", nargs="+", choices=list(manifest["maps"]), default=list(manifest["maps"]))
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    try:
        if args.report and any(args.report.resolve().is_relative_to(root.resolve())
                               for root in (args.client, args.server, args.output)):
            raise common.SyncError("Báo cáo phải nằm ngoài cây dữ liệu nguồn/đích")
        selected = list(dict.fromkeys(args.maps))
        manifest["maps"] = {mid: manifest["maps"][mid] for mid in selected}
        common.check_maplist(common.safe(args.output, "server/settings/maplist.ini").read_bytes(), manifest["maps"])
        registry = common.safe(args.output, "server/maps/worldset.ini")
        original = registry.read_bytes()
        updated = common.register_worlds(original, [int(mid) for mid in selected])
        writes, report = common.plan(args.client, args.server, args.output, manifest)
        expected = {registry: original}
        if updated != original:
            writes[registry] = updated
        report["register_maps"] = common.check_worldset(original, [int(mid) for mid in selected])
        report["unselected_maps"] = [mid for mid in json.loads(MANIFEST.read_text())["maps"] if mid not in selected]
        report["item_tables_changed"] = []
        for side in ("client", "server"):
            path = common.safe(args.output, side + "/settings/item/questkey.txt")
            before = path.read_bytes()
            after = fix_names(before)
            if before != after:
                writes[path] = after
                expected[path] = before
                report["item_tables_changed"].append(side + "/settings/item/questkey.txt")
        if args.report:
            args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
        print(f"Đã kiểm tra {len(selected)} phòng; {len(writes)} file cần ghi; phòng chưa chọn: {report['unselected_maps']}")
        if not args.check:
            common.commit_files(writes, expected)
        return 0
    except (common.SyncError, OSError, UnicodeError, ValueError) as err:
        print(f"LỖI: {err}")
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
