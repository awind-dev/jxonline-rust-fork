#!/usr/bin/env python3
"""Convert JX data text files from GBK / TCVN3 / mixed encodings to UTF-8 BOM.

Filenames stay unchanged. Binary assets are skipped. Already-valid UTF-8 files
are left as-is unless they contain U+FFFD and a repair source is provided.
"""

from __future__ import annotations

import argparse
import os
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data"

TEXT_SUFFIXES = {
    ".txt",
    ".ini",
    ".lua",
    ".wor",
    ".tsv",
    ".json",
    ".csv",
    ".cfg",
    ".lst",
    ".htm",
    ".html",
    ".xml",
    ".md",
}

BINARY_SUFFIXES = {
    ".spr",
    ".jpg",
    ".jpeg",
    ".png",
    ".gif",
    ".bmp",
    ".tga",
    ".mp3",
    ".wav",
    ".pak",
    ".dat",
    ".ttf",
    ".ttc",
    ".fnt",
    ".dll",
    ".exe",
    ".bin",
    ".zip",
    ".rar",
    ".7z",
    ".mp4",
    ".avi",
    ".ogg",
    ".dds",
    ".mesh",
    ".ani",
    ".mpc",
    ".wor.bak",
    ".flt",
}

SKIP_DIRS = {"roledb", ".git", "original-jxonline-minhphung"}

# TCVN3 (ABC / VLTK) single-byte Vietnamese. Values verified against the
# 8012aa4c5 item-table conversion, plus remaining standard TCVN3 letters.
# Bytes 0x80-0x9F are left unmapped except the curly quotes seen in those tables.
TCVN3 = {
    0x93: "\u201c",
    0x94: "\u201d",
    0xA1: "Ă",
    0xA2: "Â",
    0xA3: "Ê",
    0xA4: "Ô",
    0xA5: "Ơ",
    0xA6: "Ư",
    0xA7: "Đ",
    0xA8: "ă",
    0xA9: "â",
    0xAA: "ê",
    0xAB: "ô",
    0xAC: "ơ",
    0xAD: "ư",
    0xAE: "đ",
    0xB5: "à",
    0xB6: "ả",
    0xB7: "ã",
    0xB8: "á",
    0xB9: "ạ",
    0xBB: "ằ",
    0xBC: "ẳ",
    0xBD: "ẵ",
    0xBE: "ắ",
    0xC6: "ặ",
    0xC7: "ầ",
    0xC8: "ẩ",
    0xC9: "ẫ",
    0xCA: "ấ",
    0xCB: "ậ",
    0xCC: "è",
    0xCE: "ẻ",
    0xCF: "ẽ",
    0xD0: "é",
    0xD1: "ẹ",
    0xD2: "ề",
    0xD3: "ể",
    0xD4: "ễ",
    0xD5: "ế",
    0xD6: "ệ",
    0xD7: "ì",
    0xD8: "ỉ",
    0xDC: "ĩ",
    0xDD: "í",
    0xDE: "ị",
    0xDF: "ò",
    0xE1: "ỏ",
    0xE2: "õ",
    0xE3: "ó",
    0xE4: "ọ",
    0xE5: "ồ",
    0xE6: "ổ",
    0xE7: "ỗ",
    0xE8: "ố",
    0xE9: "ộ",
    0xEA: "ờ",
    0xEB: "ở",
    0xEC: "ỡ",
    0xED: "ớ",
    0xEE: "ợ",
    0xEF: "ù",
    0xF1: "ủ",
    0xF2: "ũ",
    0xF3: "ú",
    0xF4: "ụ",
    0xF5: "ừ",
    0xF6: "ử",
    0xF7: "ữ",
    0xF8: "ứ",
    0xF9: "ự",
    0xFA: "ỳ",
    0xFB: "ỷ",
    0xFC: "ỹ",
    0xFD: "ý",
    0xFE: "ỵ",
}

VN_LETTERS = set(TCVN3.values())


def decode_tcvn3(data: bytes) -> str:
    out = []
    for b in data:
        if b < 0x80:
            out.append(chr(b))
        else:
            out.append(TCVN3.get(b, chr(b)))
    return "".join(out)


def ascii_latin_count(data: bytes) -> int:
    return sum(1 for b in data if 65 <= b <= 90 or 97 <= b <= 122)


def latin_count(text: str) -> int:
    return sum(1 for c in text if ("A" <= c <= "Z") or ("a" <= c <= "z"))


def cjk_count(text: str) -> int:
    return sum(1 for c in text if "\u4e00" <= c <= "\u9fff")


def vn_count(text: str) -> int:
    return sum(1 for c in text if c in VN_LETTERS)


def classify_chunk(data: bytes) -> str:
    if not data or all(b < 128 for b in data):
        return "ascii"
    try:
        text = data.decode("utf-8")
        if "\ufffd" not in text:
            return "utf8"
    except UnicodeDecodeError:
        pass

    tcvn = decode_tcvn3(data)
    tcvn_vn = vn_count(tcvn)
    ascii_latin = ascii_latin_count(data)

    try:
        gbk = data.decode("gbk")
    except UnicodeDecodeError:
        return "tcvn3" if tcvn_vn else "unknown"

    gbk_cjk = cjk_count(gbk)
    gbk_latin = latin_count(gbk)
    if gbk_cjk:
        if gbk_latin < ascii_latin:
            return "tcvn3"
        return "gbk"
    if tcvn_vn:
        return "tcvn3"
    return "gbk"


def decode_chunk(data: bytes) -> tuple[str, str]:
    kind = classify_chunk(data)
    if kind == "ascii":
        return data.decode("ascii"), kind
    if kind == "utf8":
        return data.decode("utf-8"), kind
    if kind == "gbk":
        return data.decode("gbk"), kind
    if kind == "tcvn3":
        return decode_tcvn3(data), kind
    # Last resort: prefer TCVN3 when high bytes look Vietnamese, else GBK replace.
    tcvn = decode_tcvn3(data)
    if vn_count(tcvn):
        return tcvn, "tcvn3"
    return data.decode("gbk", errors="replace"), "unknown"


def convert_line(line: bytes) -> tuple[bytes, Counter]:
    stats: Counter = Counter()
    if b"\t" in line:
        parts = line.split(b"\t")
        out = []
        for part in parts:
            text, kind = decode_chunk(part)
            stats[kind] += 1
            out.append(text.encode("utf-8"))
        return b"\t".join(out), stats

    if b"=" in line and not line.lstrip().startswith((b";", b"#", b"[")):
        key, value = line.split(b"=", 1)
        key_text, key_kind = decode_chunk(key)
        val_text, val_kind = decode_chunk(value)
        stats[key_kind] += 1
        stats[val_kind] += 1
        return key_text.encode("utf-8") + b"=" + val_text.encode("utf-8"), stats

    text, kind = decode_chunk(line)
    stats[kind] += 1
    return text.encode("utf-8"), stats


def newline_style(data: bytes) -> bytes:
    if b"\r\n" in data:
        return b"\r\n"
    if b"\r" in data and b"\n" not in data:
        return b"\r"
    return b"\n"


def convert_bytes(data: bytes) -> tuple[bytes, Counter]:
    stats: Counter = Counter()
    nl = newline_style(data)
    # Keep a trailing newline if the original had one.
    ends_nl = data.endswith(b"\n") or data.endswith(b"\r")
    raw_lines = data.splitlines()
    converted = []
    for line in raw_lines:
        new_line, line_stats = convert_line(line)
        stats.update(line_stats)
        converted.append(new_line)
    body = nl.join(converted)
    if ends_nl:
        body += nl
    return b"\xef\xbb\xbf" + body, stats


def is_probably_binary(path: Path, data: bytes) -> bool:
    if path.suffix.lower() in BINARY_SUFFIXES:
        return True
    sample = data[:8192]
    if b"\x00" in sample:
        return True
    return False


def is_text_candidate(path: Path) -> bool:
    suffix = path.suffix.lower()
    if suffix in BINARY_SUFFIXES:
        return False
    if suffix in TEXT_SUFFIXES or suffix == "":
        return True
    return False


def file_encoding_kind(data: bytes) -> str:
    if not data:
        return "empty"
    if all(b < 128 for b in data):
        return "ascii"
    if data.startswith(b"\xef\xbb\xbf"):
        try:
            text = data.decode("utf-8-sig")
        except UnicodeDecodeError:
            return "utf8_bom_invalid"
        return "utf8_bom_fffd" if "\ufffd" in text else "utf8_bom"
    try:
        text = data.decode("utf-8")
        return "utf8_fffd" if "\ufffd" in text else "utf8"
    except UnicodeDecodeError:
        pass
    try:
        data.decode("gbk")
        # Whole-file GBK may still be TCVN3 that happens to be valid GBK.
        kinds = Counter()
        for line in data.splitlines() or [data]:
            if b"\t" in line:
                for part in line.split(b"\t"):
                    kinds[classify_chunk(part)] += 1
            elif b"=" in line:
                key, value = line.split(b"=", 1)
                kinds[classify_chunk(key)] += 1
                kinds[classify_chunk(value)] += 1
            else:
                kinds[classify_chunk(line)] += 1
        if kinds["tcvn3"] and kinds["gbk"]:
            return "mixed"
        if kinds["tcvn3"] and not kinds["gbk"]:
            return "tcvn3"
        return "gbk"
    except UnicodeDecodeError:
        kinds = Counter()
        for line in data.splitlines() or [data]:
            if b"\t" in line:
                for part in line.split(b"\t"):
                    kinds[classify_chunk(part)] += 1
            else:
                kinds[classify_chunk(line)] += 1
        if kinds["gbk"] and kinds["tcvn3"]:
            return "mixed"
        if kinds["tcvn3"]:
            return "tcvn3"
        if kinds["gbk"]:
            return "gbk"
        return "unknown"


def iter_data_files(root: Path):
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in SKIP_DIRS]
        for name in filenames:
            yield Path(dirpath) / name


def inventory(root: Path) -> Counter:
    counts: Counter = Counter()
    for path in iter_data_files(root):
        data = path.read_bytes()
        if is_probably_binary(path, data) or not is_text_candidate(path):
            counts["binary_or_skipped"] += 1
            continue
        counts[file_encoding_kind(data)] += 1
    return counts


def convert_tree(root: Path, dry_run: bool) -> Counter:
    stats: Counter = Counter()
    for path in iter_data_files(root):
        data = path.read_bytes()
        if is_probably_binary(path, data) or not is_text_candidate(path):
            stats["skipped_binary"] += 1
            continue
        kind = file_encoding_kind(data)
        if kind in {"ascii", "utf8", "utf8_bom", "empty"}:
            stats["already_utf8"] += 1
            continue
        if kind in {"utf8_fffd", "utf8_bom_fffd"}:
            stats["utf8_fffd"] += 1
            print(f"FFFD {path.relative_to(ROOT)}", file=sys.stderr)
            continue
        converted, chunk_stats = convert_bytes(data)
        # Round-trip check: decoded UTF-8 must not introduce replacement chars
        # unless the source already had unknown bytes.
        text = converted.decode("utf-8-sig")
        if "\ufffd" in text:
            stats["convert_fffd"] += 1
            print(f"WARN replacement after convert {path.relative_to(ROOT)}", file=sys.stderr)
        stats[f"converted_{kind}"] += 1
        stats["converted"] += 1
        stats.update({f"chunk_{k}": v for k, v in chunk_stats.items()})
        if not dry_run:
            path.write_bytes(converted)
    return stats


def restore_broken_item_tables() -> None:
    """Restore HorseRes/ArmorRes from the pre-mojibake git parent, then convert."""
    import subprocess

    targets = [
        "data/client/settings/item/HorseRes.txt",
        "data/server/settings/item/HorseRes.txt",
        "data/client/settings/item/ArmorRes.txt",
        "data/server/settings/item/ArmorRes.txt",
    ]
    for rel in targets:
        raw = subprocess.check_output(["git", "show", f"8012aa4c5^:{rel}"], cwd=ROOT)
        (ROOT / rel).write_bytes(raw)
        print(f"restored {rel} from 8012aa4c5^ ({len(raw)} bytes)")


def repair_magicattrib_ge(source: Path | None) -> None:
    dest = ROOT / "data/server/settings/item/magicattrib_ge.txt"
    if not dest.exists():
        return
    current = dest.read_text(encoding="utf-8-sig").splitlines()
    names: list[str] | None = None
    if source and source.exists():
        src_lines = source.read_bytes().splitlines()
        names = []
        for raw in src_lines[1 : len(current)]:
            name = raw.split(b"\t")[0]
            names.append(decode_tcvn3(name))
        print(f"magicattrib_ge names from {source} ({len(names)} rows)")
    repaired = [current[0]]
    for i, line in enumerate(current[1:]):
        cols = line.split("\t")
        if names and i < len(names):
            cols[0] = names[i]
        else:
            name = cols[0]
            if "\ufffd" not in name:
                try:
                    raw = name.encode("gbk")
                    cols[0] = decode_tcvn3(raw)
                except UnicodeEncodeError:
                    pass
        repaired.append("\t".join(cols))
    body = "\r\n".join(repaired)
    if dest.read_bytes().endswith(b"\n"):
        body += "\r\n"
    dest.write_bytes(b"\xef\xbb\xbf" + body.encode("utf-8"))
    text = dest.read_text(encoding="utf-8-sig")
    print(
        "repaired magicattrib_ge:",
        "fffd",
        text.count("\ufffd"),
        "sample",
        text.splitlines()[1].split("\t")[0],
    )


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inventory", action="store_true")
    parser.add_argument("--dry-run", action="store_true")
    parser.add_argument("--convert", action="store_true")
    parser.add_argument("--restore-broken-res", action="store_true")
    parser.add_argument("--repair-magicattrib-ge", action="store_true")
    parser.add_argument(
        "--magicattrib-source",
        type=Path,
        default=Path(
            "/home/serenity/Downloads/jx2016 (Copy 1)/jx2016/server/"
            "rolevalueladder_setting/item/004/magicattrib_ge.txt"
        ),
    )
    parser.add_argument("--root", type=Path, default=DATA)
    args = parser.parse_args()

    if args.restore_broken_res:
        restore_broken_item_tables()
    if args.repair_magicattrib_ge:
        repair_magicattrib_ge(args.magicattrib_source if args.magicattrib_source.exists() else None)

    if args.inventory:
        counts = inventory(args.root)
        for key, value in sorted(counts.items()):
            print(f"{key:20} {value}")
        return 0

    if args.convert or args.dry_run:
        stats = convert_tree(args.root, dry_run=args.dry_run or not args.convert)
        mode = "dry-run" if args.dry_run or not args.convert else "convert"
        print(f"{mode} stats:")
        for key, value in sorted(stats.items()):
            print(f"{key:20} {value}")
        return 0

    parser.print_help()
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
