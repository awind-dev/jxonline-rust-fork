#!/usr/bin/env python3
"""Đối chiếu số liệu Nga My SHXT/6.0 (#110), không sửa dữ liệu game.

Cần Lua 5.4. Hai root chứa settings/{skills,missles}.txt và script/skill/emei.lua.
Bộ đối chứng lấy tại commit 0bfad1cfe9c1a05caaedbcf954b5d972296201b7,
nhánh chore/dump-emei-scripts-99, dưới re/dump/server_6_0/.
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
import sys

from emei_epic100 import EPIC, SYNERGIES

SKILLS = (77, 79, 80, 82, 85, 86, 88, 89, 91, 92, 93, 206, 207,
          243, 252, 282, 328, 329, 331, 332, 380, 385)
LEVELS = (1, 10, 20)
FILES = ("settings/skills.txt", "settings/missles.txt", "script/skill/emei.lua")
# Compare declarations literally: blank is distinct from zero. This tool does
# not guess the original engine's defaults or call raw data a combat result.
SKILL_FIELDS = ("SkillStyle", "IsAura", "AttackRadius", "MslsGenerate", "MslsGenerateData",
                "MisslesForm", "ChildSkillId", "ChildSkillLevel", "ChildSkillNum", "EventSkillLevel",
                "IsMelee", "WaitTime", "SkillCostType", "CostValue", "IsPhysical", "IsUseAR",
                "StartEvent", "StartSkillId", "FlyEvent", "FlySkillId", "FlyEventTime",
                "CollideEvent", "CollidSkillId", "VanishedEvent", "VanishedSkillId",
                "ReqLevel", "MaxLevel", "EqtLimit", "HorseLimit", "DoHurt", "Param1", "Param2",
                "StopWhenMove", "ByMissle", "TargetOnly", "TargetEnemy", "TargetAlly", "TargetSelf")
MISSILE_FIELDS = ("MoveKind", "FollowKind", "ColFollowTarget", "MissleHeight", "CollidRange",
                  "IsRangeDmg", "DmgRange", "DmgInterval", "LifeTime", "Speed", "Zspeed", "Zacc",
                  "LoopPlay", "ColVanish", "AutoExplode")
REFERENCE_COMMIT = "0bfad1cfe9c1a05caaedbcf954b5d972296201b7"
REFERENCE_HASHES = {
    "settings/skills.txt":"d0184102ec13fbd0671524e01d4c4820b8c931ff124fdafba822946e8fb390d4",
    "settings/missles.txt":"e1f7ca1d130605d67920f7e83bc9ad9191c2fdda0248a221f7d2aa2759b7eb22",
    "script/skill/emei.lua":"f83443d13ab1bf77267e2affbb93ded5fdbf716755acc21a2291df0c8c399166",
}
# No io/os/package/debug/require is exposed to game scripts. The host owns the
# instruction hook and file reads. Loading/evaluation errors are fatal, never 0.
LUA_HOST = r'''
local codefile, rate = arg[1], tonumber(arg[2])
local f=assert(io.open(codefile, "rb")); local code=f:read("*a"); f:close()
code=code:gsub("^\239\187\191", "")
local env={math=math, floor=math.floor, ceil=math.ceil, mod=math.fmod,
 min=math.min,max=math.max,abs=math.abs, pairs=pairs,ipairs=ipairs,
 type=type,tonumber=tonumber,tostring=tostring,unpack=table.unpack, getn=function(t) return #t end,
 format=string.format, nTocDoLuyenSkillNgaMy=rate}
env.Include=function(path)
 assert(path:lower():gsub("/","\\") == "\\script\\global\\pgaming\\configserver\\configall.lua",
 "unexpected Include: "..tostring(path))
end
local steps=0
debug.sethook(function() steps=steps+1; assert(steps<1000,"Lua instruction budget exceeded") end,"",10000)
assert(load(code,"@"..codefile,"t",env))()
assert(type(env.GetSkillLevelData)=="function", "missing GetSkillLevelData")
for i,q in ipairs(REQUESTS) do
 local value=env.GetSkillLevelData(q[1],q[2],q[3])
 assert(type(value)=="string", "non-string skill result")
 assert(not value:find("[\r\n\t]"), "invalid numeric result")
 print(i.."\t"..value)
end
'''


def resolve(root: Path, relative: str) -> Path:
    """Windows-style lookup, with no absolute path or traversal from input tables."""
    parts = relative.replace("\\", "/").lstrip("/").split("/")
    if any(p in ("", ".", "..") for p in parts):
        raise ValueError(f"Đường dẫn dữ liệu không hợp lệ: {relative}")
    p = root
    for part in parts:
        matches = [c for c in p.iterdir() if c.name.casefold() == part.casefold()]
        if len(matches) != 1:
            raise ValueError(f"Thiếu hoặc trùng tên file: {relative}")
        p = matches[0]
    return p


def read_table(path: Path, key: str, needed_ids=None) -> dict[int, dict[str, str]]:
    data = path.read_bytes()
    try:
        text = data.decode("utf-8-sig")
    except UnicodeDecodeError:
        # The supplied 6.0 dump mixes encodings in names/descriptions. Latin-1
        # preserves bytes; all compared headers/numbers/attribute keys are ASCII.
        text = data.decode("latin1")
    reader = csv.DictReader(io.StringIO(text), delimiter="\t")
    if key not in (reader.fieldnames or []):
        raise ValueError(f"Thiếu cột {key}: {path}")
    result = {}
    for row in reader:
        raw = row.get(key, "").strip()
        if not raw:
            continue
        n = int(raw)
        if needed_ids is not None and n not in needed_ids:
            continue
        if n in result:
            raise ValueError(f"ID bị lặp {n}: {path}")
        result[n] = {k: (v or "").strip() for k, v in row.items() if k}
    return result


def lua_string(s: str) -> str:
    return '"' + ''.join(f"\\{b:03d}" for b in s.encode("utf-8")) + '"'


def evaluate(lua: str, script: Path, requests: list[tuple[str, str, int]], rate: int) -> list:
    literal = '{' + ','.join('{'+lua_string(a)+','+lua_string(d)+','+str(l)+'}' for a,d,l in requests) + '}'
    host = LUA_HOST.replace("REQUESTS", literal)
    proc = subprocess.run([lua, "-", str(script), str(rate)], input=host,
                          text=True, capture_output=True, timeout=15)
    if proc.returncode:
        raise ValueError(f"Lua không chạy được {script}: {proc.stderr.strip()}")
    lines = proc.stdout.splitlines()
    if len(lines) != len(requests):
        raise ValueError("Lua trả thiếu/thừa kết quả")
    values = []
    for i, line in enumerate(lines, 1):
        prefix, sep, value = line.partition("\t")
        if prefix != str(i) or not sep:
            raise ValueError("Thứ tự kết quả Lua không hợp lệ")
        if value == "":
            values.append(None)  # Declared in table but absent from Lua: not a zero.
        elif re.fullmatch(r"-?\d+,-?\d+,-?\d+", value):
            values.append(tuple(map(int, value.split(','))))
        else:
            raise ValueError(f"Kết quả không phải bộ ba số nguyên: {value!r}")
    return values


def read_source(root: Path, lua: str, skill_ids=SKILLS) -> dict:
    files = {rel: resolve(root, rel) for rel in FILES}
    skills = read_table(files[FILES[0]], "SkillId", set(skill_ids))
    points, excluded, requests, keys = {}, [], [], []
    for sid in skill_ids:
        if sid not in skills:
            raise ValueError(f"Thiếu kỹ năng trong phạm vi: {sid}")
        row = skills[sid]
        if row.get("LvlSetScript", "").replace("\\", "/").lstrip("/").casefold() != FILES[2]:
            raise ValueError(f"Kỹ năng {sid} không dùng emei.lua")
        for field in SKILL_FIELDS:
            if field in row:
                points[(sid, "table."+field, 0)] = row[field]
        mid = int(row.get("ChildSkillId", "0") or 0)
        # Buffs/melee reference a child SkillId; do not mistake 282 -> 281
        # for a missing missile. Preserve the child table and the resolution trace.
        if mid and mid != sid and row.get("SkillStyle") in ("1", "2"):
            sub = read_table(files[FILES[0]], "SkillId", {mid}).get(mid)
            if sub and int(sub.get("ChildSkillId", "0") or 0) > 0:
                for field in SKILL_FIELDS:
                    if field in sub:
                        points[(sid, "child_table."+field, 0)] = sub[field]
                mid = int(sub["ChildSkillId"])
        if mid:
            missile = read_table(files[FILES[1]], "MissleId", {mid}).get(mid)
            if missile is None:
                raise ValueError(f"Thiếu missile {mid} của skill {sid}")
            points[(sid, "missile.resolved_id", 0)] = str(mid)
            for field in MISSILE_FIELDS:
                if field in missile:
                    points[(sid, "missile."+field, 0)] = missile[field]
        for level in LEVELS + ((30,) if sid == 252 else ()):
            for n in range(1, 21):
                attr, data = row.get(f"LvlSetting{n}", ""), row.get(f"LvlData{n}", "")
                if not attr:
                    continue
                attr = attr.lower()
                if attr == "skill_skillexp_v" or attr.startswith("addskillexp"):
                    excluded.append((sid, attr, "EXP luyện kỹ năng ngoài bảng epic"))
                    continue
                if not attr.isascii() or not data.isascii():
                    raise ValueError(f"Khóa Lua không phải ASCII của skill {sid}")
                keys.append((sid, attr, level))
                requests.append((attr, data, level))
    # 6.0's missing config only affects training EXP (outside #100's table).
    # Prove combat results are invariant instead of inventing a server setting.
    values = evaluate(lua, files[FILES[2]], requests, 1)
    alternate = evaluate(lua, files[FILES[2]], requests, 2)
    for (_,attr,_),a,b in zip(keys,values,alternate):
        if (re.fullmatch(r"addskilldamage\d+",attr) and a is not None and b is not None
                and a[0] not in skill_ids and b[0] not in skill_ids):
            continue
        if a != b:
            raise ValueError("Chỉ số cần đối chiếu phụ thuộc cấu hình luyện skill chưa có")
    for (sid, attr, level), value in zip(keys, values):
        if re.fullmatch(r"addskilldamage\d+", attr) and value is not None:
            if value[0] not in skill_ids:
                excluded.append((sid, attr, f"đích {value[0]} ngoài danh sách SHXT của epic"))
                continue
            attr = f"addskilldamage[{value[0]}]"  # Align by target, not column number.
        points[(sid, "lua."+attr, level)] = value  # Declared order: last value wins.
    return {"points": points, "excluded": sorted(set(excluded)),
            "sha256": {rel: hashlib.sha256(p.read_bytes()).hexdigest() for rel,p in files.items()}}


def compare(shxt: dict, reference: dict) -> list[dict]:
    rows = []
    for key in sorted(shxt["points"].keys() | reference["points"].keys()):
        a, b = shxt["points"].get(key), reference["points"].get(key)
        # Presence matters: absent declaration differs from declared empty result.
        present_a, present_b = key in shxt["points"], key in reference["points"]
        rows.append({"skill":key[0], "field":key[1], "level":key[2],
                     "shxt":a, "reference_6_0":b,
                     "shxt_declared":present_a, "reference_declared":present_b,
                     "same":present_a == present_b and a == b})
    return rows


def epic_coverage(rows: list[dict]) -> list[dict]:
    indexed={(r["skill"],r["field"],r["level"]):r for r in rows}
    result=[]
    checks=[]
    for sid,attrs in sorted(EPIC.items()):
        for name,expected in attrs.items():
            raw=name.startswith(("table.","missile."))
            field,_,component=name.partition(":")
            checks.append((sid,field if raw else "lua."+field,int(component or 0),
                           (0,) if raw else LEVELS+((30,) if sid==252 else ()),expected))
    for sid,target,value in SYNERGIES:
        checks.append((sid,f"lua.addskilldamage[{target}]",2,(20,),(value,)))
    for sid,field,component,levels,expected in checks:
        assert len(levels)==len(expected)
        a,b=[],[]
        for level in levels:
            row=indexed.get((sid,field,level),{})
            def value(which):
                v=row.get(which)
                if field.startswith("lua."):
                    return v[component] if v is not None else None
                try: return int(v)
                except (ValueError,TypeError): return v
            a.append(value("shxt")); b.append(value("reference_6_0"))
        result.append({"skill":sid,"field":field,"component":component,"levels":levels,
                       "epic_expected":expected,"shxt":a,"reference_6_0":b,
                       "shxt_matches_epic":list(expected)==a,"same":a==b})
    return result


def markdown(rows: list[dict], shxt: dict, reference: dict) -> str:
    def cell(v):
        if v is None: return "∅"
        if isinstance(v,(tuple,list)):return ",".join(map(str,v))
        return str(v).replace("|",r"\|").replace("\n"," ") or "(trống)"
    out = ["# Đối chiếu dữ liệu Nga My (#110)", "",
           "Chỉ so sánh khai báo/bộ ba Lua, không kết luận luật hay sát thương cuối của engine.",
           "∅ = không có kết quả số; cờ declared trong JSON phân biệt thiếu khai báo với Lua trả rỗng.",
           "EXP luyện skill bị loại. Kết quả chiến đấu đã kiểm tra bất biến với hai giá trị fixture tốc độ luyện 1/2.", "",
           f"Tổng {len(rows)} điểm: {sum(r['same'] for r in rows)} trùng, {sum(not r['same'] for r in rows)} khác.", "",
           "## Nguồn, quyết định và cách chạy lại", "",
           f"Bộ 6.0: commit `{REFERENCE_COMMIT}`, nhánh `chore/dump-emei-scripts-99`, ba file dưới `re/dump/server_6_0/`.",
           "SHXT: ba file tương ứng dưới `data/client/`. Phía 6.0 bắt buộc dùng bản server vì client SHXT không chứa dữ liệu đối chứng của phiên bản 6.0.",
           "Bảng 6.0 lẫn encoding: giữ byte qua Latin-1 khi UTF-8 không hợp lệ; chỉ so sánh khóa/số ASCII, không diễn giải tên/mô tả.",
           "`configall.lua` không có trong bộ dump. Chỉ thay tốc độ luyện EXP bằng fixture 1/2 để kiểm tra tính độc lập; không coi đó là cấu hình server thật.", "",
           "[Quyết định người dùng](https://github.com/huynq55-v3/jxonline-rust/issues/110#issuecomment-8068618803): giữ SHXT cho mọi chênh lệch mới, ghi nhận khác biệt.",
           "ReqLevel 80 đã được chốt ở #100/#107 và tiếp tục do #107 theo dõi; không mở việc trùng. PR #523 không sửa dữ liệu.",
           "Các nghi ngờ về sát thương 88/91/328/380 và thời gian 86/89/206/207 từ bản tham khảo đã chỉnh sửa không tái hiện trong bộ 6.0 này.", "",
           "Cần Python >= 3.10 và Lua 5.4. Xuất đúng ba file từ commit trên vào một thư mục riêng, giữ đường dẫn con `settings/` và `script/skill/`:", "",
           "```sh",
           "git fetch https://github.com/huynq55-v3/jxonline-rust.git chore/dump-emei-scripts-99",
           "# Với mỗi file F: settings/skills.txt, settings/missles.txt, script/skill/emei.lua",
           f"# git show {REFERENCE_COMMIT}:re/dump/server_6_0/$F > /tmp/jx110-reference/$F",
           "python3 scripts/audit_emei_skills.py --shxt-root data/client --reference-root /tmp/jx110-reference --json-out /tmp/emei-audit.json --markdown-out /tmp/emei-audit.md",
           "python3 -m unittest discover -s scripts -p 'test_audit_emei_skills.py' -v",
           "```", "",
           "JSON chứa toàn bộ từng điểm và cờ khai báo. Markdown chứa mọi chênh lệch, từng giá trị epic và toàn bộ thuộc tính Lua. Đầu ra bắt buộc nằm ngoài hai cây dữ liệu nguồn.", "",
           "## SHA-256 nguồn", "", "| File | SHXT | 6.0 |", "|---|---|---|"]
    out += [f"| {f} | {shxt['sha256'][f]} | {reference['sha256'][f]} |" for f in FILES]
    out += ["", "## Mọi điểm khác", "", "| Skill | Trường | Cấp | SHXT | 6.0 |", "|---|---|---|---|---|"]
    out += [f"| {r['skill']} | {r['field']} | {r['level'] or 'bảng'} | {cell(r['shxt'])} | {cell(r['reference_6_0'])} |" for r in rows if not r['same']]
    out += ["", "## Bao phủ từng kỹ năng", "", "| Skill | Số điểm | Trùng | Khác |", "|---|---|---|---|"]
    for sid in sorted({r['skill'] for r in rows}):
        group=[r for r in rows if r['skill']==sid]
        out.append(f"| {sid} | {len(group)} | {sum(r['same'] for r in group)} | {sum(not r['same'] for r in group)} |")
    out += ["", "## Từng giá trị của snapshot epic #100", "",
            "Cột cấp theo thứ tự 1/10/20; 252 có thêm 30. Cấp 0 là bảng, đường cộng dồn riêng ghi cấp 20.",
            "Đây là đối chiếu số liệu; không coi các mô tả luồng BK là đã RE lại.", "",
            "| Skill | Trường (v1/v2/v3 = 0/1/2) | Cấp | Epic | SHXT | 6.0 | Kết luận |", "|---|---|---|---|---|---|---|"]
    for r in epic_coverage(rows):
        verdict="trùng" if r['same'] else "khác 6.0"
        if not r['shxt_matches_epic']: verdict+="; SHXT khác snapshot epic"
        out.append(f"| {r['skill']} | {r['field']}[{r['component']}] | {cell(r['levels'])} | {cell(r['epic_expected'])} | {cell(r['shxt'])} | {cell(r['reference_6_0'])} | {verdict} |")
    # List all declared Lua attributes, including values not mentioned in #100.
    out += ["", "## Toàn bộ thuộc tính Lua trong phạm vi", "", "| Skill | Thuộc tính | Cấp: bộ ba SHXT | 6.0 |", "|---|---|---|---|"]
    groups={}
    for r in rows:
        if r['field'].startswith('lua.'): groups.setdefault((r['skill'],r['field']),[]).append(r)
    for (sid,field),group in sorted(groups.items()):
        a=' / '.join(f"{r['level']}: {cell(r['shxt'])}" for r in group)
        b='trùng SHXT' if all(r['same'] for r in group) else ' / '.join(f"{r['level']}: {cell(r['reference_6_0'])}" for r in group)
        out.append(f"| {sid} | {field} | {a} | {b} |")
    return '\n'.join(out)+'\n'


def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--shxt-root',type=Path,required=True)
    parser.add_argument('--reference-root',type=Path,required=True)
    parser.add_argument('--lua',default='lua')
    parser.add_argument('--json-out',type=Path,required=True)
    parser.add_argument('--markdown-out',type=Path,required=True)
    args=parser.parse_args(argv)
    try:
        outputs=[args.json_out.resolve(),args.markdown_out.resolve()]
        roots=[args.shxt_root.resolve(),args.reference_root.resolve()]
        if outputs[0]==outputs[1] or any(p.is_relative_to(r) for p in outputs for r in roots):
            raise ValueError("Đầu ra phải khác nhau và nằm ngoài hai cây dữ liệu nguồn")
        actual_reference = {rel:hashlib.sha256(resolve(args.reference_root,rel).read_bytes()).hexdigest() for rel in FILES}
        if actual_reference != REFERENCE_HASHES:
            raise ValueError("Bộ đối chứng không khớp ba file của commit "+REFERENCE_COMMIT)
        source=read_source(args.shxt_root,args.lua)
        reference=read_source(args.reference_root,args.lua)
        if reference['sha256'] != REFERENCE_HASHES:
            raise ValueError("Bộ đối chứng không khớp ba file của commit "+REFERENCE_COMMIT)
        rows=compare(source,reference)
        payload={"reference_commit":REFERENCE_COMMIT,"scope_skills":SKILLS,"levels":LEVELS,"level_30_skill":252,
                 "sources":{"shxt_sha256":source['sha256'],"reference_sha256":reference['sha256']},
                 "excluded":{"shxt":source['excluded'],"reference_6_0":reference['excluded']},
                 "epic_coverage":epic_coverage(rows),"rows":rows}
        args.json_out.write_text(json.dumps(payload,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
        args.markdown_out.write_text(markdown(rows,source,reference),encoding='utf-8')
        print(f"{len(rows)} điểm; {sum(not r['same'] for r in rows)} khác. Không sửa dữ liệu nguồn.")
        return 0
    except (ValueError,OSError,subprocess.TimeoutExpired) as error:
        print(f"Lỗi đối chiếu: {error}",file=sys.stderr)
        return 1


if __name__=='__main__':
    raise SystemExit(main())
