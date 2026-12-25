"""Test công cụ #110 bằng dữ liệu tổng hợp; không cần data/ hoặc mạng."""
import contextlib
import csv
import io
import json
from pathlib import Path
import shutil
import tempfile
import unittest
from unittest.mock import patch

import audit_emei_skills as audit

LUA = shutil.which('lua5.4') or shutil.which('lua')
BASE_LUA = '''
function GetSkillLevelData(attr, data, level)
 if attr == "empty_v" then return "" end
 if attr:match("^addskilldamage") then return data..",0,75" end
 return (level*7)..",-1,"..(level*11)
end
'''
HEADER = ['SkillId','SkillName','SkillStyle','ChildSkillId','ChildSkillLevel','ReqLevel',
          'EqtLimit','IsUseAR','LvlSetScript','LvlSetting1','LvlData1','LvlSetting2','LvlData2']


def fixture(root, code=BASE_LUA):
    (root/'settings').mkdir(parents=True)
    (root/'script/skill').mkdir(parents=True)
    with (root/'settings/skills.txt').open('w',newline='',encoding='utf-8-sig') as f:
        writer=csv.DictWriter(f,fieldnames=HEADER,delimiter='\t');writer.writeheader()
        for sid in (*audit.SKILLS,281):
            writer.writerow({'SkillId':sid,'SkillName':'Kiểm thử','SkillStyle':2 if sid==282 else 0,
                'ChildSkillId':281 if sid==282 else 1,'ChildSkillLevel':1,'ReqLevel':10,
                'EqtLimit':-2,'IsUseAR':0,'LvlSetScript':r'\script\skill\emei.lua',
                'LvlSetting1':'colddamage_v','LvlData1':'base'})
    (root/'settings/missles.txt').write_text('MissleId\tSpeed\tDmgRange\n1\t12\t2\n')
    (root/'script/skill/emei.lua').write_text(code)
    return root


def change(root,sid,**fields):
    p=root/'settings/skills.txt'
    with p.open(encoding='utf-8-sig') as source:
        rows=list(csv.DictReader(source,delimiter='\t'))
    for row in rows:
        if int(row['SkillId'])==sid:row.update(fields)
    with p.open('w',newline='',encoding='utf-8-sig') as f:
        w=csv.DictWriter(f,fieldnames=HEADER,delimiter='\t');w.writeheader();w.writerows(rows)


class ParserTests(unittest.TestCase):
    def test_byte_preserving_legacy_table_and_scope_duplicates(self):
        with tempfile.TemporaryDirectory() as td:
            p=Path(td)/'table.txt'
            p.write_bytes(b'SkillId\tSkillName\tReqLevel\n80\t\xfd\xab\t90\n999\tx\t1\n999\ty\t2\n')
            self.assertEqual(audit.read_table(p,'SkillId',{80})[80]['ReqLevel'],'90')
            p.write_bytes(p.read_bytes()+b'80\tdup\t80\n')
            with self.assertRaisesRegex(ValueError,'ID bị lặp'):audit.read_table(p,'SkillId',{80})

    def test_case_insensitive_lookup_and_reject_traversal(self):
        with tempfile.TemporaryDirectory() as td:
            root=Path(td);(root/'Settings').mkdir();p=root/'Settings/Skills.TXT';p.write_text('x')
            self.assertEqual(audit.resolve(root,r'\settings\skills.txt'),p)
            for rel in ['../outside','settings/../outside','settings//skills.txt']:
                with self.assertRaises(ValueError):audit.resolve(root,rel)
            # Model a case-sensitive directory even on macOS default volumes.
            original_iterdir = Path.iterdir
            def entries(path):
                if path == root/'Settings':
                    return iter([p, root/'Settings/skills.txt'])
                return original_iterdir(path)
            with patch.object(Path, 'iterdir', entries):
                with self.assertRaises(ValueError):audit.resolve(root,'settings/skills.txt')

    def test_absent_declaration_differs_from_declared_empty_result(self):
        key=(80,'lua.empty_v',1)
        rows=audit.compare({'points':{key:None}},{'points':{}})
        self.assertFalse(rows[0]['same'])
        self.assertTrue(rows[0]['shxt_declared']);self.assertFalse(rows[0]['reference_declared'])

    def test_epic_coverage_includes_252_level_30_and_missing_fields(self):
        rows=[{'skill':252,'field':'lua.attackspeed_v','level':lv,'shxt':(v,0,0),'reference_6_0':(v,0,0)}
              for lv,v in [(1,12),(10,28),(20,46),(30,65)]]
        result=audit.epic_coverage(rows)
        value=next(r for r in result if r['skill']==252 and r['field']=='lua.attackspeed_v')
        self.assertEqual(value['levels'],(1,10,20,30));self.assertTrue(value['shxt_matches_epic'])
        missing=next(r for r in result if r['skill']==85 and r['field']=='lua.physicsenhance_p')
        self.assertFalse(missing['shxt_matches_epic'])


@unittest.skipUnless(LUA,'cần Lua 5.4 để kiểm tra thực thi')
class ExecutionTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        self.a=fixture(self.root/'a');self.b=fixture(self.root/'b')
    def tearDown(self):self.temp.cleanup()
    def read(self,root):return audit.read_source(root,LUA)

    def test_lua_executes_all_levels_and_child_skill_resolution(self):
        data=self.read(self.a)['points']
        for lv in (1,10,20):self.assertEqual(data[(80,'lua.colddamage_v',lv)],(lv*7,-1,lv*11))
        self.assertEqual(data[(252,'lua.colddamage_v',30)],(210,-1,330))
        self.assertEqual(data[(282,'table.ChildSkillId',0)],'281')
        self.assertEqual(data[(282,'missile.resolved_id',0)],'1')
        self.assertEqual(data[(282,'child_table.ChildSkillId',0)],'1')

    def test_unbound_lua_data_column_is_not_an_active_attribute(self):
        change(self.a,80,LvlSetting2='',LvlData2='unbound')
        self.assertEqual(sum(k[0]==80 and k[1].startswith('lua.') for k in self.read(self.a)['points']),3)

    def test_align_synergy_by_target_and_exclude_outside_scope(self):
        change(self.a,80,LvlSetting2='addskilldamage1',LvlData2='252')
        change(self.b,80,LvlSetting1='addskilldamage2',LvlData1='252',LvlSetting2='addskilldamage1',LvlData2='1061')
        a,b=self.read(self.a),self.read(self.b)
        self.assertEqual(a['points'][(80,'lua.addskilldamage[252]',20)],(252,0,75))
        self.assertEqual(b['points'][(80,'lua.addskilldamage[252]',20)],(252,0,75))
        self.assertTrue(any('1061' in r[2] for r in b['excluded']))
        self.assertFalse(any('1061' in k[1] for k in b['points']))

    def test_declared_duplicate_attribute_last_wins(self):
        change(self.a,80,LvlSetting2='colddamage_v',LvlData2='second')
        p=self.a/'script/skill/emei.lua'
        p.write_text(BASE_LUA.replace(' if attr == "empty_v"',' if data=="second" then return "999,0,999" end\n if attr == "empty_v"'))
        self.assertEqual(self.read(self.a)['points'][(80,'lua.colddamage_v',10)],(999,0,999))

    def test_training_exp_ignored_and_combat_dependency_rejected(self):
        code='Include("\\\\script\\\\global\\\\pgaming\\\\configserver\\\\configall.lua")\n'+BASE_LUA
        (self.a/'script/skill/emei.lua').write_text(code)
        change(self.a,80,LvlSetting2='skill_skillexp_v',LvlData2='training')
        self.assertFalse(any('skillexp' in k[1] for k in self.read(self.a)['points']))
        (self.a/'script/skill/emei.lua').write_text(BASE_LUA.replace('level*7','level*nTocDoLuyenSkillNgaMy'))
        with self.assertRaisesRegex(ValueError,'phụ thuộc'):self.read(self.a)

    def test_lua_failure_and_unsupported_include_are_fatal(self):
        for code in ['this is not lua','Include("unknown.lua")\n'+BASE_LUA,
                     'local value=os.execute("echo forbidden")\n'+BASE_LUA]:
            (self.a/'script/skill/emei.lua').write_text(code)
            with self.assertRaisesRegex(ValueError,'Lua không chạy được'):self.read(self.a)

    def test_missing_scope_skill_or_missile_is_fatal(self):
        change(self.a,80,SkillId='998')
        with self.assertRaisesRegex(ValueError,'Thiếu kỹ năng'):self.read(self.a)
        fixture(self.root/'c')
        (self.root/'c/settings/missles.txt').write_text('MissleId\tSpeed\n2\t12\n')
        with self.assertRaisesRegex(ValueError,'Thiếu missile'):self.read(self.root/'c')

    def test_empty_lua_result_is_not_zero(self):
        change(self.a,80,LvlSetting1='empty_v')
        data=self.read(self.a)['points']
        self.assertIsNone(data[(80,'lua.empty_v',1)])

    def test_comparison_stable_and_sources_unchanged(self):
        a,b=self.read(self.a),self.read(self.b)
        rows=audit.compare(a,b);self.assertTrue(all(r['same'] for r in rows))
        before={p:p.read_bytes() for p in self.root.rglob('*') if p.is_file()}
        args=['--shxt-root',str(self.a),'--reference-root',str(self.b),'--lua',LUA,
              '--json-out',str(self.root/'report.json'),'--markdown-out',str(self.root/'report.md')]
        with patch.object(audit,'REFERENCE_HASHES',b['sha256']),contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(audit.main(args),0)
            once=(self.root/'report.json').read_bytes(),(self.root/'report.md').read_bytes()
            self.assertEqual(audit.main(args),0)
            self.assertEqual(once,((self.root/'report.json').read_bytes(),(self.root/'report.md').read_bytes()))
        self.assertTrue(all(p.read_bytes()==value for p,value in before.items()))
        self.assertEqual(json.loads(once[0])['reference_commit'],audit.REFERENCE_COMMIT)

    def test_cli_rejects_changed_reference_and_output_inside_source(self):
        args=['--shxt-root',str(self.a),'--reference-root',str(self.b),'--lua',LUA,
              '--json-out',str(self.root/'report.json'),'--markdown-out',str(self.root/'report.md')]
        with contextlib.redirect_stderr(io.StringIO()):self.assertEqual(audit.main(args),1)
        before=(self.a/'settings/skills.txt').read_bytes()
        args[-3]=str(self.a/'settings/skills.txt')
        with contextlib.redirect_stderr(io.StringIO()):self.assertEqual(audit.main(args),1)
        self.assertEqual(before,(self.a/'settings/skills.txt').read_bytes())

    def test_script_instruction_budget_is_enforced(self):
        (self.a/'script/skill/emei.lua').write_text('while true do end')
        with self.assertRaisesRegex(ValueError,'instruction budget'):self.read(self.a)


if __name__=='__main__':unittest.main()
