use std::path::PathBuf;

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageFormat, ImageSampler, ImageType};
use bevy::prelude::*;
use bevy::window::{CursorIcon, CustomCursor, CustomCursorImage, PrimaryWindow, SystemCursorIcon};

use crate::jx_features::ShopState;
use crate::ui_manager::{UiPointerState, UiSurfaceKind};
use crate::{ui, Files, Form};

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
    icons: [CursorIcon; 7],
}

type CursorImage = (Image, (u16, u16));

pub(super) fn load(mut commands: Commands, files: Res<Files>, mut images: ResMut<Assets<Image>>) {
    const SLOTS: [&str; 7] = ["0", "1", "2", "3", "8", "5", "6"];
    let mut artwork = load_artwork(&files, SLOTS);
    if artwork.iter().any(Option::is_none) {
        if let Some(root) = local_vloffline_client() {
            // Only use this mount for cursor art when launching the client directly.
            let cursor_files = Files::scan_with_pak(&root, Some(&root));
            for (image, local_image) in artwork.iter_mut().zip(load_artwork(&cursor_files, SLOTS)) {
                if image.is_none() {
                    *image = local_image;
                }
            }
        }
    }
    if artwork[CursorMode::Attack as usize].is_none()
        || artwork[CursorMode::PickUp as usize].is_none()
    {
        warn!("VLOFFLINE attack or pickup cursor artwork is missing. Using system cursors for missing images.");
    }

    use SystemCursorIcon::{ContextMenu, Copy, Crosshair, Default as Arrow, Grab, Pointer};
    let fallbacks = [Arrow, Crosshair, ContextMenu, Grab, Pointer, Copy, Copy];
    let icons = std::array::from_fn(|index| match artwork[index].take() {
        Some((image, hotspot)) => CustomCursor::Image(CustomCursorImage {
            handle: images.add(image),
            hotspot,
            ..default()
        })
        .into(),
        None => fallbacks[index].into(),
    });

    commands.insert_resource(GameCursor {
        mode: CursorMode::Normal,
        icons,
    });
}

fn local_vloffline_client() -> Option<PathBuf> {
    [
        std::env::current_dir()
            .ok()
            .map(|dir| dir.join("VLOFFLINE/Client")),
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Downloads/VLOFFLINE/Client")),
    ]
    .into_iter()
    .flatten()
    .find(|root| root.join("package.ini").is_file() || root.join("Package.ini").is_file())
}

fn load_artwork(files: &Files, slots: [&str; 7]) -> [Option<CursorImage>; 7] {
    let lists: Vec<_> = [
        "Ui/Ui3/UiPublicSetting.ini",
        "Ui/UiPublicSetting.ini",
        "Ui/Ui3/公共.ini",
    ]
    .iter()
    .filter_map(|path| files.text(path))
    .filter_map(|text| {
        ui::parse_ini(&text)
            .into_iter()
            .find(|section| section.name.eq_ignore_ascii_case("CursorList"))
    })
    .collect();

    slots.map(|slot| {
        lists
            .iter()
            .filter_map(|list| list.str(slot))
            .filter_map(|path| files.read(path))
            .find_map(|bytes| decode_cursor(&bytes))
    })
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
        } else if shop.open && pointer.allows(UiSurfaceKind::ShopModal) {
            if shop.sell_mode {
                CursorMode::Sell
            } else {
                CursorMode::Buy
            }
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
