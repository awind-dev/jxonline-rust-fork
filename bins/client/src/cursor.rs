use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageFormat, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::window::{CursorIcon, CursorOptions, CustomCursor, CustomCursorImage, PrimaryWindow, SystemCursorIcon};

use crate::hud_ui::PlayerStats;
use crate::inv_ui::InventoryState;
use crate::item_hover::is_carrying_item;
use crate::jx_features::ShopState;
use crate::p0_ui::P0State;
use crate::ui_manager::{UiPointerState, UiSurfaceKind};
use crate::Form;

// In CursorMode order. Embed the loose CUR files so the client can also run
// from a different working directory or with an alternate client data root.
const CURSOR_ARTWORK: [&[u8]; 8] = [
    include_bytes!(concat!(env!("OUT_DIR"), "/normal.cur")),
    include_bytes!(concat!(env!("OUT_DIR"), "/attack.cur")),
    include_bytes!(concat!(env!("OUT_DIR"), "/talk.cur")),
    include_bytes!(concat!(env!("OUT_DIR"), "/pickup.cur")),
    include_bytes!(concat!(env!("OUT_DIR"), "/use.cur")),
    include_bytes!(concat!(env!("OUT_DIR"), "/buy.cur")),
    include_bytes!(concat!(env!("OUT_DIR"), "/sell.cur")),
    include_bytes!(concat!(env!("OUT_DIR"), "/repair.cur")),
];

#[derive(Clone, Copy, Default)]
pub(super) enum CursorMode {
    #[default]
    Normal,
    Attack,
    Talk,
    PickUp,
    Use,
    Buy,
    Sell,
    Repair,
}

impl CursorMode {
    pub(super) fn for_object(kind: &str) -> Option<Self> {
        if ["MapObj", "Box"]
            .iter()
            .any(|k| kind.eq_ignore_ascii_case(k))
        {
            Some(Self::Talk)
        } else if ["Item", "Money"]
            .iter()
            .any(|k| kind.eq_ignore_ascii_case(k))
        {
            Some(Self::PickUp)
        } else if kind.eq_ignore_ascii_case("Prop") {
            Some(Self::Use)
        } else {
            None
        }
    }
}

#[derive(Resource)]
pub(super) struct GameCursor {
    pub(super) mode: CursorMode,
    icons: [CursorIcon; 8],
}

type CursorImage = (Image, (u16, u16));

pub(super) fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    use SystemCursorIcon::{ContextMenu, Copy, Crosshair, Default as Arrow, Grab, Pointer};
    let fallbacks = [Arrow, Crosshair, ContextMenu, Grab, Pointer, Copy, Copy, Pointer];
    let icons = std::array::from_fn(|index| match decode_cursor(CURSOR_ARTWORK[index]) {
        Some((image, hotspot)) => CustomCursor::Image(CustomCursorImage {
            handle: images.add(image),
            hotspot,
            ..default()
        })
        .into(),
        None => {
            warn!("Could not decode bundled cursor {index}. Using a system cursor.");
            fallbacks[index].into()
        }
    });

    commands.insert_resource(GameCursor {
        mode: CursorMode::Normal,
        icons,
    });
}

pub(super) fn apply(
    mut commands: Commands,
    form: Res<Form>,
    cursor: Res<GameCursor>,
    shop: Res<ShopState>,
    pointer: Res<UiPointerState>,
    windows: Query<(Entity, &Window, Option<&CursorIcon>), With<PrimaryWindow>>,
) {
    let Ok((entity, window, current)) = windows.single() else {
        return;
    };
    let system_arrow = CursorIcon::default();
    let desired = if window.focused && window.cursor_position().is_some() {
        let mode = if !form.in_game {
            CursorMode::Normal
        } else if shop.open && shop.sell_mode {
            CursorMode::Sell
        } else if shop.open && shop.repair_mode {
            CursorMode::Repair
        } else if shop.open && pointer.allows(UiSurfaceKind::ShopModal) {
            CursorMode::Buy
        } else {
            cursor.mode
        };
        &cursor.icons[mode as usize]
    } else {
        &system_arrow
    };
    if current.unwrap_or(&system_arrow) != desired {
        commands.entity(entity).insert(desired.clone());
    }
}

/// The carried item takes the place of the cursor (`Wnd_RenderWindows`).
pub(super) fn hide_behind_item(
    form: Res<Form>,
    inv: Res<InventoryState>,
    p0: Res<P0State>,
    stats: Res<PlayerStats>,
    mut windows: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let visible = !is_carrying_item(&form, &inv, &p0, &stats);
    for mut options in &mut windows {
        if options.visible != visible {
            options.visible = visible;
        }
    }
}

fn decode_cursor(bytes: &[u8]) -> Option<CursorImage> {
    let [0, 0, 2, 0, count_lo, count_hi, ..] = bytes else {
        return None;
    };
    let count = usize::from(u16::from_le_bytes([*count_lo, *count_hi]));
    let directory_end = 6 + count * 16;
    let directory = bytes.get(6..directory_end)?;
    directory.chunks_exact(16).find_map(|entry| {
        let hotspot = (
            u16::from_le_bytes(entry[4..6].try_into().ok()?),
            u16::from_le_bytes(entry[6..8].try_into().ok()?),
        );
        let size = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
        if offset < directory_end {
            return None;
        }
        let bitmap = bytes.get(offset..offset.checked_add(size)?)?;

        // An ICO entry uses the same bitmap and transparency mask as CUR.
        // Decode this entry alone so the image and hotspot come from the same entry.
        let mut ico = vec![0, 0, 1, 0, 1, 0];
        ico.extend_from_slice(&entry[..4]);
        ico.extend_from_slice(&[1, 0, 0, 0]);
        ico.extend_from_slice(&entry[8..12]);
        ico.extend_from_slice(&22u32.to_le_bytes());
        ico.extend_from_slice(bitmap);

        let image = Image::from_buffer(
            &ico,
            ImageType::Format(ImageFormat::Ico),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::Default,
            RenderAssetUsages::MAIN_WORLD,
        )
        .ok()?;
        (u32::from(hotspot.0) < image.width() && u32::from(hotspot.1) < image.height())
            .then_some((image, hotspot))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(no_client_data, ignore = "cần data/client")]
    fn loads_all_bundled_cursors_without_external_files() {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .add_systems(Startup, load);
        app.update();

        let cursor = app.world().resource::<GameCursor>();
        let images = app.world().resource::<Assets<Image>>();
        let expected = [(5, 5), (5, 5), (8, 21), (7, 12), (5, 5), (2, 2), (2, 2), (2, 2)];
        for (icon, hotspot) in cursor.icons.iter().zip(expected) {
            let CursorIcon::Custom(CustomCursor::Image(icon)) = icon else {
                panic!("expected a bundled cursor image");
            };
            assert_eq!(icon.hotspot, hotspot);
            let image = images.get(&icon.handle).unwrap();
            assert_eq!((image.width(), image.height()), (32, 32));
        }
    }

    #[test]
    fn paletted_cursor_preserves_hotspot_and_transparency() {
        // A two-pixel, 8-bit CUR with a black/red palette and the first pixel masked out.
        let mut cur = vec![
            0, 0, 2, 0, 1, 0, // CUR header
            2, 1, 2, 0, 1, 0, 0, 0, 56, 0, 0, 0, 22, 0, 0, 0, // directory entry
            40, 0, 0, 0, 2, 0, 0, 0, 2, 0, 0, 0, 1, 0, 8, 0, // bitmap header
            0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0,
        ];
        cur.extend_from_slice(&[0, 0, 0, 0, 0, 0, 255, 0]); // palette
        cur.extend_from_slice(&[0, 1, 0, 0]); // color indices and padding
        cur.extend_from_slice(&[0x80, 0, 0, 0]); // transparency mask and padding

        let (image, hotspot) = decode_cursor(&cur).unwrap();
        assert_eq!(hotspot, (1, 0));
        assert_eq!(image.data.unwrap(), [0, 0, 0, 0, 255, 0, 0, 255]);
        assert!(decode_cursor(&cur[..cur.len() - 1]).is_none());
    }
}
