#!/usr/bin/env python3
"""Kiểm kê và đồng bộ nền nhiệm vụ Cái Bang từ cây đã giải nén.

--inventory chỉ kiểm kê script, không xác nhận map hoặc chạy Lua/callback.
Thiếu nguồn hay có Include hậu SHXT: báo lỗi, không đồng bộ file nào.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

import sync_quest_data as common

MANIFEST = Path(__file__).with_name("gaibang_data_manifest.json")


def inventory(client: Path, server: Path, output: Path, manifest: dict) -> dict:
    report = {"scope": "script inventory; chưa kiểm chứng callback hoặc load map",
              "files": [], "missing_sources": [], "forbidden_includes": [],
              "external_includes": []}
    scripts = {p.casefold() for p in manifest["scripts"]}
    for rel in manifest["scripts"]:
        chosen = None
        for root, path, label in ((output, "server/" + rel, "giữ nguyên đích"),
                                  (client, rel, "client SHXT"),
                                  (server, rel, "server: client thiếu")):
            candidate = common.safe(root, path)
            if candidate.is_file():
                chosen = candidate, label
                break
        if chosen is None:
            report["missing_sources"].append(rel)
            continue
        path, source = chosen
        raw = path.read_bytes()
        text = common.script_bytes(raw).decode("utf-8-sig")
        report["files"].append({"path": rel, "source": source,
                                "sha256": hashlib.sha256(raw).hexdigest(),
                                "checked": "encoding và Include tĩnh; chưa chạy Lua"})
        for ref in common.static_includes(text):
            normalized = common.include_path(ref)
            # Also validate references inside the manifest, including traversal.
            target = common.safe(output, "server/" + normalized)
            if any(normalized.casefold().startswith(p.casefold()) for p in manifest["forbidden_include_prefixes"]):
                report["forbidden_includes"].append({"script": rel, "include": normalized})
            elif normalized.casefold() not in scripts:
                report["external_includes"].append({"script": rel, "include": normalized,
                                                     "present": target.is_file()})
    return report


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client", type=Path)
    parser.add_argument("server", type=Path)
    parser.add_argument("--output", type=Path, default=Path("data"))
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--inventory", action="store_true")
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    try:
        if args.report and any(args.report.resolve().is_relative_to(root.resolve())
                               for root in (args.client, args.server, args.output)):
            raise common.SyncError("Báo cáo phải nằm ngoài cây dữ liệu nguồn/đích")
        manifest = json.loads(MANIFEST.read_text())
        report = inventory(args.client, args.server, args.output, manifest)
        blocked = bool(report["missing_sources"] or report["forbidden_includes"]
                       or any(not x["present"] for x in report["external_includes"]))
        if args.report and (args.inventory or blocked):
            args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
        if report["missing_sources"]:
            print("LỖI: thiếu nguồn bắt buộc: " + ", ".join(report["missing_sources"]))
        if report["forbidden_includes"]:
            print("LỖI: còn Include hậu SHXT: " + ", ".join(sorted({x["include"] for x in report["forbidden_includes"]})))
        missing = sorted({x["include"] for x in report["external_includes"] if not x["present"]})
        if missing:
            print("LỖI: thiếu Include ngoài manifest: " + ", ".join(missing))
        if args.inventory or blocked:
            print(f"{len(report['files'])}/{len(manifest['scripts'])} script đã kiểm kê; chưa xác nhận map/callback")
            return int(blocked)
        return common.main(MANIFEST)
    except (common.SyncError, OSError, UnicodeError, ValueError) as err:
        print(f"LỖI: {err}")
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
