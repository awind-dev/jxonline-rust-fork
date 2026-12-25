//! Player choices kept between runs: window mode and size, music and sound volume.
//!
//! The original launcher keeps `FullScreen` in `config.ini` and has one fixed size, 800x600.
//! Here the window size is a choice too, used only when the game runs in a window.

use std::path::{Path, PathBuf};

use bevy::prelude::*;
use bevy::window::{Monitor, MonitorSelection, OnMonitor, PrimaryWindow, WindowMode, WindowPosition};

use crate::ui::parse_ini;

/// Window sizes on offer, smallest first.
pub const SIZES: [(u32, u32); 7] =
    [(800, 600), (1024, 768), (1280, 720), (1366, 768), (1600, 900), (1920, 1080), (2560, 1440)];

const MAX_VOLUME: u8 = 100;

/// A file of the user's configuration directory.
pub fn config_file(name: &str) -> Option<PathBuf> {
    let dir = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    dir("XDG_CONFIG_HOME")
        .or_else(|| dir("APPDATA"))
        .or_else(|| dir("HOME").map(|h| h.join(".config")))
        .map(|d| d.join("jxonline").join(name))
}

/// Shortcut key preset chosen in the Options window (`[ShortcutSet]`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ShortcutSet {
    #[default]
    Modern,
    Default,
    Mix,
}

impl ShortcutSet {
    pub const ALL: [Self; 3] = [Self::Modern, Self::Default, Self::Mix];

    pub fn label(self) -> &'static str {
        match self {
            Self::Modern => "Modern",
            Self::Default => "Mặc định",
            Self::Mix => "Kết hợp",
        }
    }

    pub fn ini_value(self) -> &'static str {
        match self {
            Self::Modern => "Modern",
            Self::Default => "Default",
            Self::Mix => "Mix",
        }
    }

    pub fn parse_ini(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "modern" | "0" => Some(Self::Modern),
            "default" | "1" | "mac_dinh" => Some(Self::Default),
            "mix" | "2" | "ket_hop" => Some(Self::Mix),
            _ => None,
        }
    }

    pub fn step(self, forward: bool) -> Self {
        let idx = Self::ALL.iter().position(|&s| s == self).unwrap_or(0);
        let len = Self::ALL.len();
        let next = if forward { (idx + 1) % len } else { (idx + len - 1) % len };
        Self::ALL[next]
    }
}

#[derive(Resource, Clone, PartialEq, Debug)]
pub struct Options {
    pub fullscreen: bool,
    pub size: (u32, u32),
    /// Percent.
    pub music: u8,
    /// Percent.
    pub sound: u8,
    /// Toggle overhead player name tags.
    pub show_player_name: bool,
    /// Toggle overhead player life bars.
    pub show_player_life: bool,
    /// Active hotkey preset (`Modern`, `Mặc định`, `Kết hợp`).
    pub shortcut_set: ShortcutSet,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            fullscreen: true,
            size: (1280, 720),
            music: MAX_VOLUME,
            sound: MAX_VOLUME,
            show_player_name: true,
            show_player_life: true,
            shortcut_set: ShortcutSet::Modern,
        }
    }
}

impl Options {
    fn parse(text: &str) -> Self {
        let sections = parse_ini(text);
        let raw_str = |name: &str, key: &str| -> Option<&str> {
            sections.iter().find(|s| s.name == name)?.str(key)
        };
        let num = |name: &str, key: &str| -> Option<u32> {
            raw_str(name, key)?.parse().ok()
        };
        let default = Self::default();
        let size = num("Display", "Width").zip(num("Display", "Height"));
        let volume = |key: &str| num("Audio", key).filter(|v| *v <= MAX_VOLUME as u32).map(|v| v as u8);
        Self {
            fullscreen: num("Display", "FullScreen").map_or(default.fullscreen, |v| v != 0),
            size: size.filter(|s| SIZES.contains(s)).unwrap_or(default.size),
            music: volume("Music").unwrap_or(default.music),
            sound: volume("Sound").unwrap_or(default.sound),
            show_player_name: num("Interface", "ShowPlayerName").map_or(default.show_player_name, |v| v != 0),
            show_player_life: num("Interface", "ShowPlayerLife").map_or(default.show_player_life, |v| v != 0),
            shortcut_set: raw_str("Interface", "ShortcutSet")
                .and_then(ShortcutSet::parse_ini)
                .unwrap_or(default.shortcut_set),
        }
    }

    pub fn load() -> Self {
        let text = config_file("options.ini").and_then(|p| std::fs::read_to_string(p).ok());
        Self::parse(&text.unwrap_or_default())
    }

    fn to_ini(&self) -> String {
        format!(
            "[Display]\nFullScreen={}\nWidth={}\nHeight={}\n\n[Audio]\nMusic={}\nSound={}\n\n[Interface]\nShowPlayerName={}\nShowPlayerLife={}\nShortcutSet={}\n",
            self.fullscreen as u8,
            self.size.0,
            self.size.1,
            self.music,
            self.sound,
            self.show_player_name as u8,
            self.show_player_life as u8,
            self.shortcut_set.ini_value(),
        )
    }

    fn write(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.to_ini())
    }

    pub fn save(&self) {
        let Some(path) = config_file("options.ini") else { return };
        if let Err(e) = self.write(&path) {
            warn!("could not save the options: {e}");
        }
    }

    /// Mode and size the window opens with. `forced` is the `JX_WINDOW` size, which wins for
    /// this run and leaves the saved choice alone.
    pub fn start_window(&self, forced: Option<(u32, u32)>) -> (WindowMode, (u32, u32)) {
        let windowed = forced.is_some() || !self.fullscreen;
        (window_mode(!windowed), forced.unwrap_or(self.size))
    }
}

pub fn window_mode(fullscreen: bool) -> WindowMode {
    if fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}

/// Value of `JX_WINDOW`, such as `800x600`.
pub fn parse_size(v: &str) -> Option<(u32, u32)> {
    let (w, h) = v.split_once('x')?;
    Some((w.trim().parse().ok()?, h.trim().parse().ok()?))
}

/// The next offered size above or below `now` that fits a monitor of size `max`.
pub fn step_size(now: (u32, u32), up: bool, max: Option<(u32, u32)>) -> Option<(u32, u32)> {
    let area = |s: (u32, u32)| s.0 * s.1;
    let mut fits = SIZES.into_iter().filter(|s| max.is_none_or(|m| s.0 <= m.0 && s.1 <= m.1));
    if up {
        fits.find(|s| area(*s) > area(now))
    } else {
        fits.rfind(|s| area(*s) < area(now))
    }
}

pub type WindowQuery<'w, 's> =
    Query<'w, 's, (&'static mut Window, Option<&'static OnMonitor>), With<PrimaryWindow>>;

/// Size of the window's monitor in the same logical pixels as the window size.
pub fn monitor_size(on: Option<&OnMonitor>, monitors: &Query<&Monitor>) -> Option<(u32, u32)> {
    let m = on.and_then(|o| monitors.get(o.0).ok()).or_else(|| monitors.iter().next())?;
    let logical = |px: u32| (px as f64 / m.scale_factor).round() as u32;
    Some((logical(m.physical_width), logical(m.physical_height)))
}

pub fn window_size(w: &Window) -> (u32, u32) {
    (w.width().round() as u32, w.height().round() as u32)
}

/// A requested window size that the window manager may not have applied yet.
#[derive(Resource, Default)]
pub struct PendingSize(Option<(Timer, (u32, u32), u8)>);

impl PendingSize {
    /// Leaving full screen, a window manager first restores the size from before it, which
    /// overrides a size asked for at the same time. So the size is asked for again a few times.
    const TRIES: u8 = 5;

    pub fn ask(&mut self, size: (u32, u32)) {
        self.0 = Some((Timer::from_seconds(0.2, TimerMode::Repeating), size, Self::TRIES));
    }

    pub fn cancel(&mut self) {
        self.0 = None;
    }
}

pub fn resize_window(
    time: Res<Time>,
    mut pending: ResMut<PendingSize>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
) {
    let Some((timer, size, tries)) = pending.0.as_mut() else { return };
    let first = *tries == PendingSize::TRIES;
    if !timer.tick(time.delta()).just_finished() && !first {
        return;
    }
    if window_size(&window) != *size {
        window.resolution.set(size.0 as f32, size.1 as f32);
    }
    *tries -= 1;
    // Keep the whole window on the screen. Only a change of this value moves the window, so it
    // is cleared first and centred when the new size is in place.
    window.position = if first {
        WindowPosition::Automatic
    } else {
        WindowPosition::Centered(MonitorSelection::Current)
    };
    if *tries == 0 {
        pending.0 = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_survive_a_save_and_a_load() {
        let dir = std::env::temp_dir().join(format!("jx-options-{}", std::process::id()));
        let path = dir.join("jxonline").join("options.ini");
        let o = Options {
            fullscreen: false,
            size: (1600, 900),
            music: 0,
            sound: 35,
            show_player_name: false,
            show_player_life: true,
            shortcut_set: ShortcutSet::Mix,
        };
        o.write(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(Options::parse(&text), o);
    }

    #[test]
    fn shortcut_set_parses_round_trips_and_defaults_safely() {
        assert_eq!(Options::default().shortcut_set, ShortcutSet::Modern);
        // Legacy options.ini without ShortcutSet defaults safely to Modern.
        assert_eq!(
            Options::parse("[Interface]\nShowPlayerName=0\nShowPlayerLife=1\n").shortcut_set,
            ShortcutSet::Modern
        );
        // Invalid value falls back to Modern.
        assert_eq!(
            Options::parse("[Interface]\nShortcutSet=bogus\n").shortcut_set,
            ShortcutSet::Modern
        );
        // Round-trip all 3 presets plus legacy/numeric aliases.
        for set in ShortcutSet::ALL {
            let o = Options { shortcut_set: set, ..default() };
            assert_eq!(Options::parse(&o.to_ini()).shortcut_set, set);
        }
        assert_eq!(ShortcutSet::parse_ini("0"), Some(ShortcutSet::Modern));
        assert_eq!(ShortcutSet::parse_ini("mac_dinh"), Some(ShortcutSet::Default));
        assert_eq!(ShortcutSet::parse_ini("DEFAULT"), Some(ShortcutSet::Default));
        assert_eq!(ShortcutSet::parse_ini("ket_hop"), Some(ShortcutSet::Mix));
        assert_eq!(ShortcutSet::parse_ini("2"), Some(ShortcutSet::Mix));
        // Cyclic stepping forward and backward.
        assert_eq!(ShortcutSet::Modern.step(true), ShortcutSet::Default);
        assert_eq!(ShortcutSet::Default.step(true), ShortcutSet::Mix);
        assert_eq!(ShortcutSet::Mix.step(true), ShortcutSet::Modern);
        assert_eq!(ShortcutSet::Modern.step(false), ShortcutSet::Mix);
        assert_eq!(ShortcutSet::Mix.step(false), ShortcutSet::Default);
        assert_eq!(ShortcutSet::Default.step(false), ShortcutSet::Modern);
    }

    #[test]
    fn overhead_toggles_default_true_and_parse_independently() {
        let d = Options::default();
        assert!(d.show_player_name && d.show_player_life);
        let parsed = Options::parse("[Interface]\nShowPlayerName=0\nShowPlayerLife=oops\n");
        assert!(!parsed.show_player_name);
        assert!(parsed.show_player_life);
    }

    #[test]
    fn missing_or_broken_values_use_the_defaults() {
        assert_eq!(Options::parse(""), Options::default());
        assert!(Options::default().fullscreen);
        let broken = "[Display]\nFullScreen=x\nWidth=5\nHeight=99999\n[Audio]\nMusic=-1\nSound=900\n";
        assert_eq!(Options::parse(broken), Options::default());
        // One bad value does not lose the others.
        let o = Options::parse("[Display]\nFullScreen=0\nWidth=oops\n[Audio]\nMusic=40\n");
        assert_eq!((o.fullscreen, o.size, o.music), (false, Options::default().size, 40));
    }

    #[test]
    fn only_sizes_that_fit_the_monitor_are_offered() {
        let hd = Some((1920, 1080));
        assert_eq!(step_size((1600, 900), true, hd), Some((1920, 1080)));
        assert_eq!(step_size((1920, 1080), true, hd), None);
        assert_eq!(step_size((1920, 1080), true, None), Some((2560, 1440)));
        assert_eq!(step_size((800, 600), false, hd), None);
        // A size set by dragging the window edge steps to its neighbours.
        assert_eq!(step_size((1000, 700), true, hd), Some((1024, 768)));
        assert_eq!(step_size((1000, 700), false, hd), Some((800, 600)));
    }

    #[test]
    fn jx_window_wins_over_the_saved_choice() {
        let o = Options { fullscreen: true, size: (1600, 900), ..default() };
        assert_eq!(o.start_window(None), (window_mode(true), (1600, 900)));
        assert_eq!(o.start_window(parse_size("800x600")), (WindowMode::Windowed, (800, 600)));
        let windowed = Options { fullscreen: false, ..o };
        assert_eq!(windowed.start_window(parse_size("junk")), (WindowMode::Windowed, (1600, 900)));
    }
}
