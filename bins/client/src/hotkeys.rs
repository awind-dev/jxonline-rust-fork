//! Centralized hotkey lookup table supporting the two SHXT 2006 shortcut presets:
//! - `Default` (`Mặc định`, `\Ui\autoexec.lua`)
//! - `Mix` (`Kết hợp`, `\Ui\船鳍配置.lua`)

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::options::{Options, ShortcutSet};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum HotkeyAction {
    OpenOptions,
    ToggleStatus,
    ToggleInventory,
    ToggleSkills,
    ToggleQuests,
    ToggleTeam,
    ToggleMinimap,
    ToggleWorldMap,
    ToggleRun,
    ToggleSit,
    ToggleHorse,
    TogglePlayerName,
    TogglePlayerLife,
    CyclePkMode,
    ToggleAuto,
    ToggleAutoBuff,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SkillKeyMode {
    /// Casts the bound skill directly (`Kết hợp` / `DirectShortcutSkill`).
    DirectCast,
    /// Selects the bound skill into the right-click slot (`Mặc định` / `ShortcutSkill`).
    SelectRightSkill,
}

pub const SKILL_KEYS_DEFAULT: [(KeyCode, &str); 9] = [
    (KeyCode::KeyQ, "Q"),
    (KeyCode::KeyW, "W"),
    (KeyCode::KeyE, "E"),
    (KeyCode::KeyA, "A"),
    (KeyCode::KeyS, "S"),
    (KeyCode::KeyD, "D"),
    (KeyCode::KeyZ, "Z"),
    (KeyCode::KeyX, "X"),
    (KeyCode::KeyC, "C"),
];

pub const SKILL_KEYS_MIX: [(KeyCode, &str); 9] = [
    (KeyCode::F2, "F2"),
    (KeyCode::F3, "F3"),
    (KeyCode::F4, "F4"),
    (KeyCode::F5, "F5"),
    (KeyCode::F6, "F6"),
    (KeyCode::F7, "F7"),
    (KeyCode::F8, "F8"),
    (KeyCode::F9, "F9"),
    (KeyCode::F10, "F10"),
];

/// Returns the active [`ShortcutSet`] from an optional [`Options`] resource.
#[inline]
pub fn active_set(options: Option<&Options>) -> ShortcutSet {
    options.map_or_else(ShortcutSet::default, |o| o.shortcut_set)
}

pub fn skill_hotkeys(set: ShortcutSet) -> &'static [(KeyCode, &'static str)] {
    match set {
        ShortcutSet::Default => &SKILL_KEYS_DEFAULT,
        ShortcutSet::Mix => &SKILL_KEYS_MIX,
    }
}

pub fn skill_key_label(set: ShortcutSet, idx: usize) -> Option<&'static str> {
    skill_hotkeys(set).get(idx).map(|&(_, label)| label)
}

pub fn skill_key_mode(set: ShortcutSet) -> SkillKeyMode {
    match set {
        ShortcutSet::Default => SkillKeyMode::SelectRightSkill,
        ShortcutSet::Mix => SkillKeyMode::DirectCast,
    }
}

pub fn overhead_key_labels(set: ShortcutSet) -> (&'static str, &'static str) {
    match set {
        ShortcutSet::Default => ("F7", "F8"),
        ShortcutSet::Mix => ("L", "B"),
    }
}

pub fn is_action_pressed(keys: &ButtonInput<KeyCode>, set: ShortcutSet, action: HotkeyAction) -> bool {
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if alt {
        return false;
    }
    match action {
        HotkeyAction::OpenOptions => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::F2),
            ShortcutSet::Mix => keys.just_pressed(KeyCode::KeyN),
        },
        HotkeyAction::ToggleStatus => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::F3),
            ShortcutSet::Mix => keys.just_pressed(KeyCode::KeyW),
        },
        HotkeyAction::ToggleInventory => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::F4),
            ShortcutSet::Mix => keys.just_pressed(KeyCode::KeyQ),
        },
        HotkeyAction::ToggleSkills => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::F5),
            ShortcutSet::Mix => keys.just_pressed(KeyCode::KeyE),
        },
        HotkeyAction::ToggleQuests => !ctrl && keys.just_pressed(KeyCode::F12),
        HotkeyAction::ToggleTeam => !ctrl && keys.just_pressed(KeyCode::KeyP),
        HotkeyAction::ToggleMinimap => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::Tab),
            ShortcutSet::Mix => keys.just_pressed(KeyCode::KeyV) || (!ctrl && keys.just_pressed(KeyCode::Tab)),
        },
        HotkeyAction::ToggleWorldMap => !ctrl && keys.just_pressed(KeyCode::KeyG),
        HotkeyAction::ToggleRun => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::KeyR),
            ShortcutSet::Mix => false,
        },
        HotkeyAction::ToggleSit => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::KeyV),
            ShortcutSet::Mix => false,
        },
        HotkeyAction::ToggleHorse => !ctrl && keys.just_pressed(KeyCode::KeyM),
        HotkeyAction::TogglePlayerName => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::F7),
            ShortcutSet::Mix => !ctrl && keys.just_pressed(KeyCode::KeyL),
        },
        HotkeyAction::TogglePlayerLife => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::F8),
            ShortcutSet::Mix => !ctrl && keys.just_pressed(KeyCode::KeyB),
        },
        HotkeyAction::CyclePkMode => match set {
            ShortcutSet::Default => {
                (!ctrl && keys.just_pressed(KeyCode::F9)) || (ctrl && keys.just_pressed(KeyCode::KeyH))
            }
            ShortcutSet::Mix => ctrl && keys.just_pressed(KeyCode::KeyH),
        },
        HotkeyAction::ToggleAuto => match set {
            ShortcutSet::Default => false,
            ShortcutSet::Mix => !ctrl && keys.just_pressed(KeyCode::KeyZ),
        },
        HotkeyAction::ToggleAutoBuff => match set {
            ShortcutSet::Default => !ctrl && keys.just_pressed(KeyCode::KeyB),
            ShortcutSet::Mix => false,
        },
    }
}

pub fn pressed_skill_slot(keys: &ButtonInput<KeyCode>, set: ShortcutSet) -> Option<usize> {
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    if ctrl || alt {
        return None;
    }
    skill_hotkeys(set)
        .iter()
        .position(|&(kc, _)| keys.just_pressed(kc))
}

/// Drop-in replacement for `Res<ButtonInput<KeyCode>>` that resolves bindings via [`Options::shortcut_set`].
#[derive(SystemParam)]
pub struct Hotkeys<'w> {
    pub keys: Res<'w, ButtonInput<KeyCode>>,
    pub options: Option<Res<'w, Options>>,
}

impl Hotkeys<'_> {
    pub fn set(&self) -> ShortcutSet {
        active_set(self.options.as_deref())
    }

    pub fn pressed(&self, action: HotkeyAction) -> bool {
        is_action_pressed(&self.keys, self.set(), action)
    }

    #[allow(dead_code)]
    pub fn skill_slot_pressed(&self) -> Option<usize> {
        pressed_skill_slot(&self.keys, self.set())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_ACTIONS: [HotkeyAction; 16] = [
        HotkeyAction::OpenOptions,
        HotkeyAction::ToggleStatus,
        HotkeyAction::ToggleInventory,
        HotkeyAction::ToggleSkills,
        HotkeyAction::ToggleQuests,
        HotkeyAction::ToggleTeam,
        HotkeyAction::ToggleMinimap,
        HotkeyAction::ToggleWorldMap,
        HotkeyAction::ToggleRun,
        HotkeyAction::ToggleSit,
        HotkeyAction::ToggleHorse,
        HotkeyAction::TogglePlayerName,
        HotkeyAction::TogglePlayerLife,
        HotkeyAction::CyclePkMode,
        HotkeyAction::ToggleAuto,
        HotkeyAction::ToggleAutoBuff,
    ];

    fn make_keys(code: KeyCode, ctrl: bool, alt: bool) -> ButtonInput<KeyCode> {
        let mut keys = ButtonInput::<KeyCode>::default();
        if ctrl {
            keys.press(KeyCode::ControlLeft);
        }
        if alt {
            keys.press(KeyCode::AltLeft);
        }
        keys.press(code);
        keys
    }

    fn triggered_actions(keys: &ButtonInput<KeyCode>, set: ShortcutSet) -> Vec<HotkeyAction> {
        ALL_ACTIONS
            .into_iter()
            .filter(|&a| is_action_pressed(keys, set, a))
            .collect()
    }

    #[test]
    fn default_mode_matches_autoexec_and_prevents_conflicts() {
        let set = ShortcutSet::Default;
        assert_eq!(active_set(None), ShortcutSet::Default);
        assert_eq!(skill_key_mode(set), SkillKeyMode::SelectRightSkill);
        assert_eq!(skill_hotkeys(set).len(), 9);
        assert_eq!(overhead_key_labels(set), ("F7", "F8"));

        for (kc, act) in [
            (KeyCode::F2, HotkeyAction::OpenOptions),
            (KeyCode::F3, HotkeyAction::ToggleStatus),
            (KeyCode::F4, HotkeyAction::ToggleInventory),
            (KeyCode::F5, HotkeyAction::ToggleSkills),
            (KeyCode::F12, HotkeyAction::ToggleQuests),
            (KeyCode::KeyP, HotkeyAction::ToggleTeam),
            (KeyCode::Tab, HotkeyAction::ToggleMinimap),
            (KeyCode::KeyG, HotkeyAction::ToggleWorldMap),
            (KeyCode::KeyR, HotkeyAction::ToggleRun),
            (KeyCode::KeyV, HotkeyAction::ToggleSit),
            (KeyCode::KeyM, HotkeyAction::ToggleHorse),
            (KeyCode::F7, HotkeyAction::TogglePlayerName),
            (KeyCode::F8, HotkeyAction::TogglePlayerLife),
            (KeyCode::F9, HotkeyAction::CyclePkMode),
            (KeyCode::KeyB, HotkeyAction::ToggleAutoBuff),
        ] {
            let k = make_keys(kc, false, false);
            assert_eq!(triggered_actions(&k, set), vec![act], "default key {kc:?}");
            assert_eq!(pressed_skill_slot(&k, set), None, "default key {kc:?} must not trigger skill");
            assert!(triggered_actions(&make_keys(kc, false, true), set).is_empty());
        }

        // Ctrl+H cycles PK in Default mode.
        assert_eq!(
            triggered_actions(&make_keys(KeyCode::KeyH, true, false), set),
            vec![HotkeyAction::CyclePkMode]
        );

        // Q/W/E/A/S/D/Z/X/C map exclusively to skill slots 0..=8 (no Auto/Status/Skills conflict).
        let skill_keys = [
            KeyCode::KeyQ, KeyCode::KeyW, KeyCode::KeyE,
            KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD,
            KeyCode::KeyZ, KeyCode::KeyX, KeyCode::KeyC,
        ];
        for (idx, kc) in skill_keys.into_iter().enumerate() {
            let k = make_keys(kc, false, false);
            assert!(triggered_actions(&k, set).is_empty(), "default skill key {kc:?} conflicted");
            assert_eq!(pressed_skill_slot(&k, set), Some(idx));
            assert!(pressed_skill_slot(&make_keys(kc, true, false), set).is_none());
        }
        // I does not open Inventory in Default mode.
        assert!(triggered_actions(&make_keys(KeyCode::KeyI, false, false), set).is_empty());
    }

    #[test]
    fn mix_mode_matches_preset_and_prevents_conflicts() {
        let set = ShortcutSet::Mix;
        assert_eq!(skill_key_mode(set), SkillKeyMode::DirectCast);
        assert_eq!(skill_hotkeys(set).len(), 9);
        assert_eq!(overhead_key_labels(set), ("L", "B"));

        for (kc, ctrl, act) in [
            (KeyCode::KeyN, false, HotkeyAction::OpenOptions),
            (KeyCode::KeyN, true, HotkeyAction::OpenOptions),
            (KeyCode::KeyW, false, HotkeyAction::ToggleStatus),
            (KeyCode::KeyW, true, HotkeyAction::ToggleStatus),
            (KeyCode::KeyQ, false, HotkeyAction::ToggleInventory),
            (KeyCode::KeyQ, true, HotkeyAction::ToggleInventory),
            (KeyCode::KeyE, false, HotkeyAction::ToggleSkills),
            (KeyCode::KeyE, true, HotkeyAction::ToggleSkills),
            (KeyCode::KeyV, false, HotkeyAction::ToggleMinimap),
            (KeyCode::KeyV, true, HotkeyAction::ToggleMinimap),
            (KeyCode::Tab, false, HotkeyAction::ToggleMinimap),
            (KeyCode::F12, false, HotkeyAction::ToggleQuests),
            (KeyCode::KeyP, false, HotkeyAction::ToggleTeam),
            (KeyCode::KeyG, false, HotkeyAction::ToggleWorldMap),
            (KeyCode::KeyM, false, HotkeyAction::ToggleHorse),
            (KeyCode::KeyL, false, HotkeyAction::TogglePlayerName),
            (KeyCode::KeyB, false, HotkeyAction::TogglePlayerLife),
            (KeyCode::KeyH, true, HotkeyAction::CyclePkMode),
            (KeyCode::KeyZ, false, HotkeyAction::ToggleAuto),
        ] {
            let k = make_keys(kc, ctrl, false);
            assert_eq!(triggered_actions(&k, set), vec![act], "mix key {kc:?} ctrl={ctrl}");
            assert_eq!(pressed_skill_slot(&k, set), None);
            assert!(triggered_actions(&make_keys(kc, ctrl, true), set).is_empty());
        }

        // F2..F10 map exclusively to skill slots 0..=8 (no PK/window conflict).
        let f_keys = [
            KeyCode::F2, KeyCode::F3, KeyCode::F4,
            KeyCode::F5, KeyCode::F6, KeyCode::F7,
            KeyCode::F8, KeyCode::F9, KeyCode::F10,
        ];
        for (idx, kc) in f_keys.into_iter().enumerate() {
            let k = make_keys(kc, false, false);
            assert!(triggered_actions(&k, set).is_empty(), "mix skill key {kc:?} conflicted");
            assert_eq!(pressed_skill_slot(&k, set), Some(idx));
        }
    }
}
