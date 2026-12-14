use jx_data::{DataRoot, IniFile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldState {
    Loaded {
        regions: i32,
        indoor: bool,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    },
    MissingWor,
    BadWor,
    NoFolder,
}

#[derive(Debug, Clone)]
pub struct WorldSlot {
    pub index: i32,
    pub id: i32,
    pub folder: String,
    pub state: WorldState,
}

/// `KSubWorldSet::Load` then `KSubWorld::LoadMap`, stopping at the `.wor` rect.
///
/// The rect is a bounding box. Cells with no region file are empty ground, and
/// the original server skips them. This step does not open those files.
pub fn load_worlds(root: &DataRoot) -> Vec<WorldSlot> {
    let Ok(world_text) = root.read_text(r"\maps\WorldSet.ini") else {
        return Vec::new();
    };
    let worldset = IniFile::parse(&world_text);
    let count = worldset.get_int("Init", "Count", 0);

    let maplist = root
        .read_text(r"\settings\MapList.ini")
        .map(|text| IniFile::parse(&text))
        .unwrap_or_default();

    let mut slots = Vec::with_capacity(count as usize);
    for index in 0..count {
        let id = worldset.get_int("World", &format!("World{index:02}"), 0);
        let folder = maplist
            .get("List", &id.to_string())
            .unwrap_or("")
            .to_string();
        let state = if folder.is_empty() {
            WorldState::NoFolder
        } else {
            wor_state(root, &folder)
        };
        slots.push(WorldSlot {
            index,
            id,
            folder,
            state,
        });
    }
    slots
}

fn wor_state(root: &DataRoot, folder: &str) -> WorldState {
    let path = format!(r"\maps\{folder}.wor");
    let text = match root.read_text(&path) {
        Ok(t) => t,
        Err(_) => match crate::pak_overlay::PakOverlay::global().read_text(&path) {
            Some(t) => t,
            None => return WorldState::MissingWor,
        },
    };
    let wor = IniFile::parse(&text);
    let Some((left, top, right, bottom)) = wor.get_rect("MAIN", "rect") else {
        return WorldState::BadWor;
    };
    let width = right - left + 1;
    let height = bottom - top + 1;
    if width <= 0 || height <= 0 {
        return WorldState::BadWor;
    }
    WorldState::Loaded {
        regions: width * height,
        indoor: wor.get_int("MAIN", "IsInDoor", 0) != 0,
        left,
        top,
        right,
        bottom,
    }
}
