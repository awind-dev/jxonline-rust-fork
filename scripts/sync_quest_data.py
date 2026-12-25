#!/usr/bin/env python3
"""Đồng bộ dữ liệu nhiệm vụ môn phái từ cây đã giải nén; không thay luật Lua.

Công cụ được gọi qua wrapper/manifest riêng của từng môn phái.
--check chỉ kiểm tra/lập danh sách. Bỏ --check để bổ sung file còn thiếu.
File đích đã có luôn được giữ nguyên (bản dịch/bản vá do task khác quản lý).
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import stat
import struct
import tempfile

from sync_thuy_yen import BOM, SyncError
from convert_data_utf8 import convert_bytes

MANIFEST = Path(__file__).with_name("tangmen_data_manifest.json")


def static_includes(text: str) -> list[str]:
    """Read literal Include calls anywhere in Lua, excluding comments/strings.

    This is a dependency scan, not Lua execution or a complete syntax checker.
    Unsupported dynamic paths fail closed rather than being treated as absent.
    """
    tokens: list[tuple[str, str]] = []
    i = 0
    while i < len(text):
        if text[i].isspace():
            i += 1
            continue
        comment = text.startswith("--", i)
        start = i + 2 if comment else i
        long = re.match(r"\[(=*)\[", text[start:])
        if long:
            end_tag = "]" + long[1] + "]"
            begin = start + long.end()
            end = text.find(end_tag, begin)
            if end < 0:
                raise SyncError("Lua: chuỗi/chú thích dài chưa kết thúc")
            if not comment:
                tokens.append(("string", text[begin:end]))
            i = end + len(end_tag)
        elif comment:
            end = text.find("\n", start)
            i = len(text) if end < 0 else end + 1
        elif text[i] in ("'", '"'):
            quote = text[i]
            i += 1
            value = []
            supported = True
            while i < len(text) and text[i] != quote:
                if text[i] == "\\" and i + 1 < len(text):
                    i += 1
                    escapes = {"a": "\a", "b": "\b", "f": "\f", "n": "\n",
                               "r": "\r", "t": "\t", "v": "\v",
                               "\\": "\\", "'": "'", '"': '"', "\n": "\n"}
                    if text[i] not in escapes:
                        supported = False
                    value.append(escapes.get(text[i], text[i]))
                else:
                    value.append(text[i])
                i += 1
            if i == len(text):
                raise SyncError("Lua: chuỗi chưa kết thúc")
            tokens.append(("string" if supported else "unsupported_string", "".join(value)))
            i += 1
        else:
            ident = re.match(r"[A-Za-z_][A-Za-z_0-9]*", text[i:])
            if ident:
                tokens.append(("ident", ident[0]))
                i += ident.end()
            else:
                tokens.append(("symbol", text[i]))
                i += 1
    paths = []
    for i, token in enumerate(tokens):
        if token != ("ident", "Include"):
            continue
        if i and tokens[i-1] in (("symbol", "."), ("symbol", ":"), ("ident", "function")):
            continue
        if i + 1 < len(tokens) and tokens[i+1][0] in ("string", "unsupported_string"):
            if tokens[i+1][0] == "unsupported_string":
                raise SyncError("Include có escape chưa được hỗ trợ")
            paths.append(tokens[i+1][1])
            continue
        if tokens[i+1:i+2] != [("symbol", "(")]:
            continue
        args = tokens[i+2:i+4]
        if len(args) != 2 or args[0][0] != "string" or args[1] != ("symbol", ")"):
            raise SyncError("Include dùng đường dẫn động/đối số chưa được hỗ trợ")
        paths.append(args[0][1])
    return paths


def include_path(ref: str) -> str:
    """Normalize Lua's virtual root before comparison and filesystem lookup."""
    parts = ref.replace("\\", "/").split("/")
    if ".." in parts or "\0" in ref:
        raise SyncError(f"Include có đường dẫn không hợp lệ: {ref}")
    path = "/".join(p for p in parts if p not in ("", "."))
    if not path:
        raise SyncError("Include có đường dẫn rỗng")
    return path


def ini_entries(raw: bytes, wanted: str) -> list[tuple[bytes, bytes, int, int]]:
    """Return entries in one section, retaining byte positions for narrow edits."""
    section = b""
    entries = []
    offset = 0
    for line in raw.splitlines(keepends=True):
        clean = line.removeprefix(BOM).split(b";", 1)[0].split(b"#", 1)[0].strip()
        if clean.startswith(b"[") and clean.endswith(b"]"):
            section = clean[1:-1].strip().lower()
        elif section == wanted.encode().lower() and b"=" in clean:
            key, value = clean.split(b"=", 1)
            entries.append((key.strip().lower(), value.strip(), offset, offset + len(line.rstrip(b"\r\n"))))
        offset += len(line)
    return entries


def world_entries(raw: bytes) -> list[tuple[int, int]]:
    rows = [(k, v) for k, v, _, _ in ini_entries(raw, "World") if k.startswith(b"world")]
    try:
        entries = [(int(k[5:]), int(v)) for k, v in rows]
        if any(k != f"world{index:02}".encode() for (k, _), (index, _) in zip(rows, entries)):
            raise ValueError("World key must match the loader's zero-padded key")
        return entries
    except ValueError as err:
        raise SyncError("WorldSet: mã map/index không hợp lệ") from err


def check_worldset(raw: bytes, ids: list[int]) -> list[int]:
    counts = [v for k, v, _, _ in ini_entries(raw, "Init") if k == b"count"]
    entries = world_entries(raw)
    if len(counts) != 1 or not counts[0].isdigit() or sorted(k for k, _ in entries) != list(range(int(counts[0]))):
        raise SyncError("WorldSet: Count/index không khớp hoặc trùng index")
    for mid in ids:
        if sum(v == mid for _, v in entries) > 1:
            raise SyncError(f"WorldSet: map {mid} trùng")
    return [mid for mid in ids if not any(v == mid for _, v in entries)]


def register_worlds(raw: bytes, ids: list[int]) -> bytes:
    missing = check_worldset(raw, ids)
    if not missing:
        return raw
    entries = [e for e in ini_entries(raw, "World") if e[0].startswith(b"world")]
    if not entries:
        raise SyncError("WorldSet rỗng: cần cấu hình runtime cơ bản trước")
    count = len(entries)
    eol = b"\r\n" if b"\r\n" in raw else b"\n"
    extra = b"".join(eol + f"World{count+i:02}={mid}".encode() for i, mid in enumerate(missing))
    end = entries[-1][3]
    result = raw[:end] + extra + raw[end:]
    _, _, start, end = next(e for e in ini_entries(result, "Init") if e[0] == b"count")
    line = re.sub(rb"(?i)(Count\s*=\s*)\d+", lambda m: m[1] + str(count + len(missing)).encode(), result[start:end], count=1)
    return result[:start] + line + result[end:]


def check_maplist(raw: bytes, maps: dict[str, str]) -> None:
    entries = ini_entries(raw, "List")
    for mid, folder in maps.items():
        values = [v for k, v, _, _ in entries if k == mid.encode()]
        if len(values) != 1:
            raise SyncError(f"MapList: map {mid} thiếu hoặc trùng")
        try:
            actual = values[0].decode("utf-8")
        except UnicodeDecodeError:
            actual = values[0].decode("gbk")
        if actual.replace("\\", "/").casefold() != folder.casefold():
            raise SyncError(f"MapList: map {mid} không trỏ tới {folder}")


def safe(root: Path, rel: str) -> Path:
    parts = PurePosixPath(rel).parts
    if not parts or rel.startswith("/") or ".." in parts or "\\" in rel:
        raise SyncError(f"Đường dẫn không hợp lệ: {rel}")
    boundary = root.resolve()
    path = root
    for part in parts:
        matches = [p for p in path.iterdir() if p.name.casefold() == part.casefold()] if path.is_dir() else []
        if len(matches) > 1:
            raise SyncError(f"Đường dẫn mơ hồ do trùng chữ hoa/thường: {rel}")
        path = matches[0] if matches else path / part.lower()
        if path.is_symlink() and not path.resolve().is_relative_to(boundary):
            raise SyncError(f"Đường dẫn thoát khỏi thư mục: {rel}")
    return path


def script_bytes(raw: bytes) -> bytes:
    if not raw.removeprefix(BOM).strip():
        raise SyncError("Script rỗng")
    if b"\0" in raw:
        raise SyncError("Script có byte NUL")
    try:
        text = raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        converted, kinds = convert_bytes(raw)
        if kinds["unknown"]:
            raise SyncError("Script có bảng mã không nhận diện được")
        text = converted.decode("utf-8-sig")
    return BOM + text.encode("utf-8")


def validate_wor(raw: bytes) -> None:
    values = [v for k, v, _, _ in ini_entries(raw, "MAIN") if k == b"rect"]
    if len(values) != 1:
        raise SyncError(".wor thiếu hoặc trùng MAIN/rect")
    rect = re.fullmatch(rb"(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)", values[0])
    if rect is None:
        raise SyncError(".wor có MAIN/rect không hợp lệ")
    left, top, right, bottom = map(int, rect.groups())
    if left > right or top > bottom:
        raise SyncError(".wor có rect đảo ngược")


def validate_region(raw: bytes) -> None:
    # Same combined Region_S/Region_C container read by jx-data::obstacles_of.
    if len(raw) < 4:
        raise SyncError("Vùng bị cắt header")
    count = struct.unpack_from("<I", raw)[0]
    table_end = 4 + count * 8
    if not 1 <= count <= 32 or table_end > len(raw):
        raise SyncError("Vùng có bảng section không hợp lệ")
    for index in range(count):
        offset, size = struct.unpack_from("<II", raw, 4 + index * 8)
        if size and table_end + offset + size > len(raw):
            raise SyncError("Section vùng vượt quá file")
        if index == 0 and size not in (0, 16 * 32 * 4):
            raise SyncError("Section vật cản sai kích thước")


def plan(client: Path, server: Path, output: Path, manifest: dict) -> tuple[dict, dict]:
    """Đọc/kiểm tra toàn bộ nguồn trước; không sửa bất kỳ file đích nào."""
    writes: dict[Path, bytes] = {}
    report = {"files": [], "external_includes": [], "maps": list(manifest["maps"]), "client_only_maps": []}

    def add(rel: str, candidates: list[tuple[Path, str, str]], lua: bool = False) -> None:
        dest = safe(output, rel)
        if dest.is_file():
            raw = dest.read_bytes()
            if not raw:
                raise SyncError(f"File đích rỗng: {rel}")
            # Validate retained scripts as well, without rewriting translation/patches.
            if lua:
                script_bytes(raw)
            source = "giữ nguyên đích"
        else:
            chosen = None
            for base, source_rel, label in candidates:
                path = safe(base, source_rel)
                if path.is_file():
                    chosen = path, label
                    break
            if chosen is None:
                raise SyncError(f"Thiếu nguồn: {rel}")
            src, source = chosen
            raw = src.read_bytes()
            if lua:
                raw = script_bytes(raw)
            if not raw:
                raise SyncError(f"Nguồn rỗng: {rel}")
            writes[dest] = raw
        report["files"].append({"path": rel, "source": source, "sha256": hashlib.sha256(raw).hexdigest()})
        if rel.lower().endswith(".wor"):
            validate_wor(raw)
        elif rel.lower().endswith(("_region_s.dat", "_region_c.dat")):
            validate_region(raw)
        if lua:
            text = script_bytes(raw).decode("utf-8-sig")
            for ref in static_includes(text):
                path = include_path(ref)
                if path.lower() not in {p.lower() for p in manifest["scripts"]}:
                    report["external_includes"].append({"script": rel, "include": path})

    for rel in manifest["scripts"]:
        add("server/" + rel, [(client, rel, "client SHXT"), (server, rel, "server 6.0: client thiếu")], True)
    for mid, map_path in manifest["maps"].items():
        rel = "maps/" + map_path
        # .wor is beside the region directory, not inside it.
        for side in ("client", "server"):
            add(f"{side}/{rel}.wor", [(client, rel + ".wor", "client SHXT"), (server, rel + ".wor", "server 6.0: client thiếu")])
        for side, suffix, source in (("client", "_region_c.dat", client), ("server", "_region_s.dat", server)):
            directory = safe(source, rel)
            # Server region data is not present in the client tree in this edition.
            preferred = safe(client, rel) if side == "server" else directory
            files = {}
            for base in (directory, preferred):
                if base.is_dir():
                    for path in base.rglob("*"):
                        if path.is_file() and path.name.lower().endswith(suffix):
                            key = path.relative_to(base).as_posix().lower()
                            files[key] = path
            if not files and side == "server":
                if mid not in manifest.get("client_only_maps", []):
                    raise SyncError(f"Map {mid}: thiếu vùng _region_s.dat chứa NPC/trap; cần giải nén maps.pak server")
                # Only maps explicitly declared geometry-only may use this.
                base = safe(client, rel)
                if base.is_dir():
                    files = {p.relative_to(base).as_posix().lower(): p for p in base.rglob("*") if p.is_file() and p.name.lower().endswith("_region_c.dat")}
                if files:
                    report["client_only_maps"].append(mid)
            if not files:
                raise SyncError(f"Map {mid}: thiếu vùng {suffix}")
            for name, path in sorted(files.items()):
                if path.is_symlink() or not path.resolve().is_relative_to(source.resolve()) and not path.resolve().is_relative_to(client.resolve()):
                    raise SyncError(f"Nguồn vùng không hợp lệ: {path}")
                label = "client SHXT" if path.resolve().is_relative_to(client.resolve()) else "server 6.0: client thiếu"
                add(f"{side}/{rel}/{name}", [(path.parent, path.name, label)])
    # External files are required in the prepared runtime, never copied wholesale
    # from server (some references are explicitly post-SHXT).
    report["missing_includes"] = sorted({x["include"] for x in report["external_includes"] if not safe(output, "server/" + x["include"]).is_file()})
    return writes, report


def commit_files(writes: dict[Path, bytes], expected: dict[Path, bytes] | None = None) -> None:
    """Stage all bytes, then publish; rollback newly added files on any exception."""
    expected = expected or {}
    staged = []
    published = []
    try:
        for dest, content in writes.items():
            dest.parent.mkdir(parents=True, exist_ok=True)
            fd, name = tempfile.mkstemp(prefix=".quest-sync-", dir=dest.parent)
            staged.append((Path(name), dest))
            with os.fdopen(fd, "wb") as stream:
                stream.write(content)
        for tmp, dest in staged:
            if dest in expected:
                if dest.read_bytes() != expected[dest]:
                    raise SyncError(f"File thay đổi sau khi kiểm tra: {dest}")
                tmp.chmod(stat.S_IMODE(dest.stat().st_mode))
                os.replace(tmp, dest)
                published.append(dest)
                continue
            # Exclusive creation also protects edits made after planning.
            with dest.open("xb") as stream:
                published.append(dest)
                stream.write(tmp.read_bytes())
    except BaseException:
        for dest in reversed(published):
            if dest in expected:
                dest.write_bytes(expected[dest])
            else:
                dest.unlink()
        raise
    finally:
        for tmp, _ in staged:
            tmp.unlink(missing_ok=True)


def main(manifest_path: Path | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("client", type=Path)
    parser.add_argument("server", type=Path)
    parser.add_argument("--output", type=Path, default=Path("data"))
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--report", type=Path, help="JSON provenance ngoài repo dữ liệu")
    args = parser.parse_args()
    try:
        if args.report and any(args.report.resolve().is_relative_to(root.resolve()) for root in (args.output, args.client, args.server)):
            raise SyncError("Báo cáo phải nằm ngoài cây dữ liệu nguồn/đích")
        manifest = json.loads((manifest_path or MANIFEST).read_text())
        check_maplist(safe(args.output, "server/settings/maplist.ini").read_bytes(), manifest["maps"])
        registry = safe(args.output, "server/maps/worldset.ini")
        old_registry = registry.read_bytes()
        new_registry = register_worlds(old_registry, [int(mid) for mid in manifest["maps"]])
        writes, report = plan(args.client, args.server, args.output, manifest)
        report["register_maps"] = check_worldset(old_registry, [int(mid) for mid in manifest["maps"]])
        if old_registry != new_registry:
            writes[registry] = new_registry
        if args.report:
            args.report.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
        print(f"{len(report['files'])} file đã kiểm tra; {len(writes)} file cần bổ sung")
        if report["missing_includes"]:
            raise SyncError("Chưa có Include ngoài manifest: " + ", ".join(report["missing_includes"]))
        if not args.check:
            commit_files(writes, {registry: old_registry})
        return 0
    except (SyncError, OSError, ValueError) as err:
        print(f"LỖI: {err}")
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
