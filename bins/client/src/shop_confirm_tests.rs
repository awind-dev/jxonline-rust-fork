use crate::inv_ui::{ClientItem, InvBagSlotBtn, InventoryState};
use crate::jx_features::{ShopConfirmAction, ShopConfirmState, ShopState};
use crate::ui_manager::{UiPointerState, UiSurfaceKind};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

fn item(repair: bool) -> ClientItem {
    ClientItem {
        uid: 17,
        name: "Vật phẩm thử".into(),
        genre: if repair { 0 } else { 1 },
        count: if repair { 1 } else { 10 },
        price: 100,
        base_price: 100,
        max_durability: 100,
        durability: 50,
        ..Default::default()
    }
}

fn world(repair: bool) -> World {
    let mut world = World::new();
    world.init_resource::<ButtonInput<MouseButton>>();
    world.init_resource::<ButtonInput<KeyCode>>();
    world.insert_resource(crate::Form {
        in_game: true,
        ..Default::default()
    });
    world.insert_resource(crate::audio::Audio::silent());
    world.init_resource::<crate::dialog_ui::DialogState>();
    world.init_resource::<crate::hud_ui::MagicItemCatalog>();
    world.insert_resource(ShopState {
        open: true,
        shop_id: 7,
        sell_mode: !repair,
        repair_mode: repair,
        ..Default::default()
    });
    world.init_resource::<crate::p0_ui::P0State>();
    world.insert_resource(crate::hud_ui::InGameUiState {
        inventory_open: true,
        ..Default::default()
    });
    world.insert_resource(InventoryState {
        bag: vec![item(repair)],
        ..Default::default()
    });
    world.insert_resource(UiPointerState {
        top_surface: Some(UiSurfaceKind::InventoryPanel),
        cursor_phys: Some(Vec2::ZERO),
        ..Default::default()
    });
    world.spawn((
        InvBagSlotBtn(0),
        ComputedNode {
            size: Vec2::splat(30.0),
            ..Default::default()
        },
        UiGlobalTransform::default(),
    ));
    world
}

#[test]
fn left_asks_but_right_sends_existing_sell_and_repair_commands() {
    for repair in [false, true] {
        for button in [MouseButton::Left, MouseButton::Right] {
            let mut world = world(repair);
            let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
            mouse.press(button);
            mouse.release(button);
            world
                .run_system_once(crate::inv_ui::update_inventory_ui)
                .unwrap();
            let shop = world.resource::<ShopState>();
            let inv = world.resource::<InventoryState>();
            if button == MouseButton::Left {
                assert!(shop.confirm.is_some());
                assert_eq!(inv.pending_sell, None);
                assert_eq!(inv.pending_repair, None);
            } else {
                assert!(shop.confirm.is_none());
                assert_eq!(
                    if repair {
                        inv.pending_repair
                    } else {
                        inv.pending_sell
                    },
                    Some(17)
                );
            }
        }
    }
}

#[test]
fn an_open_confirmation_blocks_inventory_clicks() {
    let mut world = world(false);
    world.resource_mut::<ShopState>().confirm =
        Some(ShopConfirmState::for_item(&item(false), false));
    let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
    mouse.press(MouseButton::Right);
    mouse.release(MouseButton::Right);
    world
        .run_system_once(crate::inv_ui::update_inventory_ui)
        .unwrap();
    assert!(world.resource::<InventoryState>().pending_sell.is_none());
    assert!(world.resource::<ShopState>().confirm.is_some());
}

#[test]
fn shop_open_capability_is_reset_between_servers() {
    let mut shop = ShopState::default();
    shop.apply_open("7 sell_qty=1");
    assert!(shop.sell_quantity_supported);
    assert_eq!(shop.shop_id, 7);
    shop.apply_open("8");
    assert!(!shop.sell_quantity_supported);
    assert_eq!(shop.shop_id, 8);
}

#[test]
fn sale_quantity_requires_server_capability_and_unchanged_stack() {
    let mut inv = InventoryState {
        bag: vec![item(false)],
        ..Default::default()
    };
    let mut popup = ShopConfirmState::for_item(&inv.bag[0], false);
    assert_eq!(popup.qty, 10);
    assert_eq!(popup.total(), 250);
    assert_eq!(popup.command(&inv, false).as_deref(), Some("sell 17"));
    popup.qty = 3;
    popup.input = "3".into();
    assert_eq!(popup.total(), 75);
    assert_eq!(
        popup.command(&inv, false),
        None,
        "máy chủ cũ sẽ bán cả chồng nếu bỏ qua qty"
    );
    assert_eq!(popup.command(&inv, true).as_deref(), Some("sell 17 3"));
    inv.bag[0].count = 9;
    assert_eq!(
        popup.command(&inv, true),
        None,
        "chồng đã đổi khi popup còn mở"
    );
}

#[test]
fn repair_checks_both_bag_and_equipment_and_buy_is_unchanged() {
    let mut inv = InventoryState::default();
    inv.equipped[0] = Some(item(true));
    let popup = ShopConfirmState::for_item(inv.equipped[0].as_ref().unwrap(), true);
    assert_eq!(popup.command(&inv, false).as_deref(), Some("repair 17"));
    inv.equipped[0].as_mut().unwrap().durability = 100;
    assert_eq!(popup.command(&inv, false), None);
    let buy = ShopConfirmState {
        action: ShopConfirmAction::Buy("1:2:3".into()),
        name: "Thuốc".into(),
        unit_price: 7,
        stackable: true,
        qty: 3,
        input: "3".into(),
        max_qty: 99,
        sale_quote: None,
    };
    assert_eq!(buy.command(&inv, false).as_deref(), Some("buy 1:2:3 3"));
    assert_eq!(buy.total(), 21);
}

#[test]
fn invalid_or_out_of_sync_quantity_never_becomes_a_different_sale_or_purchase() {
    let inv = InventoryState {
        bag: vec![item(false)],
        ..Default::default()
    };
    for buy in [false, true] {
        for (input, cached) in [("", 1), ("0", 1), ("11", 10), ("abc", 10), ("3", 10)] {
            let mut popup = ShopConfirmState::for_item(&inv.bag[0], false);
            if buy {
                popup.action = ShopConfirmAction::Buy("x".into());
            }
            popup.input = input.into();
            popup.qty = cached;
            assert_eq!(
                popup.command(&inv, true),
                None,
                "buy={buy}, input={input:?}, qty={cached}"
            );
        }
    }
}

#[test]
fn sale_preview_uses_existing_stack_price_including_saturation() {
    let mut expensive = item(false);
    expensive.price = i32::MAX;
    let inv = InventoryState {
        bag: vec![expensive],
        ..Default::default()
    };
    let popup = ShopConfirmState::for_item(&inv.bag[0], false);
    // Matches `ClientItem::sell_price()` / `KBuySell::Sell` (`0x081fbd50`):
    // `price.max(0).saturating_mul(count) / 4`.
    assert_eq!(popup.total(), i64::from(i32::MAX / 4));
    assert_eq!(popup.command(&inv, false).as_deref(), Some("sell 17"));
}

#[test]
fn sale_preview_rounds_low_price_partial_stack_like_server_353_475() {
    let mut cheap = item(false);
    cheap.price = 3;
    cheap.count = 10;
    let mut popup = ShopConfirmState::for_item(&cheap, false);
    assert_eq!(popup.total(), 7); // 30 / 4
    for (qty, expected) in [(1, 0), (2, 1), (3, 2), (7, 5), (10, 7)] {
        popup.qty = qty;
        popup.input = qty.to_string();
        assert_eq!(popup.total(), expected, "qty={qty}");
    }
}

#[test]
#[cfg_attr(no_client_data, ignore = "cần data/client")]
fn original_sale_repair_heading_art_exists() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
    let files = crate::files::Files::scan(&root);
    let ini = crate::ui::Ini::load(&files, "买卖确认");
    for section in ["SaleImg", "RepairImg"] {
        let path = ini.find(section).unwrap().str("Image").unwrap();
        assert!(files.spr(path).is_some(), "{path}");
    }
}

fn confirmation_world() -> (World, std::sync::mpsc::Receiver<String>) {
    let mut world = world(false);
    let (tx, sent) = std::sync::mpsc::channel();
    let (_, rx) = std::sync::mpsc::channel();
    world.insert_resource(crate::Net {
        tx,
        rx: std::sync::Mutex::new(rx),
    });
    world.init_resource::<crate::hud_ui::PlayerStats>();
    world.init_resource::<crate::window_drag::MovedWindows>();
    world.init_resource::<crate::ui_manager::UiLayoutMetrics>();
    world.init_resource::<Assets<Image>>();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
    world.insert_resource(crate::files::Files::scan(&root));
    world
        .run_system_once(
            |mut commands: Commands,
             files: Res<crate::files::Files>,
             mut images: ResMut<Assets<Image>>| {
                crate::jx_features::spawn_shop_ui(&mut commands, &files, &mut images);
            },
        )
        .unwrap();
    world.resource_mut::<UiPointerState>().active_modal = Some(UiSurfaceKind::ShopConfirm);
    (world, sent)
}

#[test]
#[cfg_attr(no_client_data, ignore = "cần data/client")]
fn confirmation_ui_never_sends_partial_sale_to_an_old_server() {
    let (mut world, sent) = confirmation_world();
    let mut popup = ShopConfirmState::for_item(&item(false), false);
    popup.qty = 3;
    popup.input = "3".into();
    world.resource_mut::<ShopState>().confirm = Some(popup);
    world
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    world
        .run_system_once(crate::jx_features::update_shop_confirm_ui)
        .unwrap();
    assert!(sent.try_recv().is_err());
    assert!(world.resource::<ShopState>().confirm.is_some());
    assert!(world.query_filtered::<&crate::bitmap_font::BitmapText, With<crate::jx_features::ShopConfirmHint>>()
        .iter(&world).any(|t| t.text == "Chưa hỗ trợ bán lẻ"));
    world.resource_mut::<ShopState>().sell_quantity_supported = true;
    world
        .run_system_once(crate::jx_features::update_shop_confirm_ui)
        .unwrap();
    assert_eq!(sent.try_recv().unwrap(), "sell 17 3");
    assert!(world.resource::<ShopState>().confirm.is_none());
    assert_eq!(
        world.resource::<InventoryState>().bag[0].count,
        10,
        "chờ server xác nhận, không tự trừ vật phẩm"
    );
}

#[test]
#[cfg_attr(no_client_data, ignore = "cần data/client")]
fn confirmation_does_not_take_enter_from_another_modal() {
    for modal in [
        None,
        Some(UiSurfaceKind::DialogModal),
        Some(UiSurfaceKind::DeathModal),
        Some(UiSurfaceKind::EscMenu),
    ] {
        let (mut world, sent) = confirmation_world();
        world.resource_mut::<ShopState>().confirm =
            Some(ShopConfirmState::for_item(&item(false), false));
        world.resource_mut::<UiPointerState>().active_modal = modal;
        world
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        world
            .run_system_once(crate::jx_features::update_shop_confirm_ui)
            .unwrap();
        assert!(sent.try_recv().is_err(), "modal={modal:?}");
        assert!(world.resource::<ShopState>().confirm.is_some());
    }
}
