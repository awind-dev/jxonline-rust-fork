//! NPC template -> stand sprite.
//! NpcS.txt (row = template id) -> NpcResType -> 人物类型.txt (folder) ->
//! 普通npc资源.txt (file per action). "Special" NPCs (the player body) are
//! composed from parts and are not handled yet.

use std::collections::HashMap;

use bevy::prelude::*;

use crate::files::Files;

#[derive(Resource, Default)]
pub struct NpcTables {
    template_res: Vec<String>,
    folders: HashMap<String, String>,
    actions: HashMap<String, Vec<String>>,
}

fn rows(text: &str) -> Vec<Vec<String>> {
    text.lines().map(|l| l.trim_end_matches('\r').split('\t').map(|c| c.trim().to_string()).collect()).collect()
}

impl NpcTables {
    pub fn load(files: &Files) -> Self {
        let mut t = Self::default();
        if let Some(npcs) = files.text("settings/NpcS.txt") {
            let r = rows(&npcs);
            if let Some(col) = r.first().and_then(|h| h.iter().position(|c| c == "NpcResType")) {
                t.template_res = r.iter().skip(1).map(|row| row.get(col).cloned().unwrap_or_default()).collect();
            }
        }
        if let Some(types) = files.text("settings/NpcRes/人物类型.txt") {
            for row in rows(&types).iter().skip(1) {
                if row.len() > 2 && row[1] == "普通npc" {
                    t.folders.insert(row[0].clone(), row[2].clone());
                }
            }
        }
        if let Some(res) = files.text("settings/npcres/普通npc资源.txt") {
            for row in rows(&res).into_iter().skip(1) {
                if !row[0].is_empty() {
                    t.actions.insert(row[0].clone(), row);
                }
            }
        }
        info!("npc tables: {} templates, {} sprite sets", t.template_res.len(), t.actions.len());
        t
    }

    pub fn res_type(&self, template: usize) -> Option<&str> {
        self.template_res.get(template).map(|s| s.as_str()).filter(|s| !s.is_empty())
    }

    /// Virtual path of the standing sprite of a resource type.
    pub fn stand(&self, res_type: &str) -> Option<String> {
        let folder = self.folders.get(res_type)?;
        let row = self.actions.get(res_type)?;
        // 普通站立1, 战斗站立, 普通站立2
        let file = [2usize, 1, 3].iter().filter_map(|&i| row.get(i)).find(|f| !f.is_empty())?;
        Some(format!("{}\\{}", folder.trim_matches('\\'), file))
    }
}
