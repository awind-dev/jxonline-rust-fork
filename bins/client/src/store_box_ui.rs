//! Chest window ("Rương chứa đồ", `KUiStoreBox`) and the "Số tiền" box (`KUiGetMoney`).
//! Both are spawned once, hidden, and follow [`P0State`] every frame.

use std::collections::HashMap;

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;
use bevy::ui::BorderGradient;

use crate::audio::{Audio, UiSound};
use crate::bag_layout::{self, btn_frame, money_text, SCALE};
use crate::bitmap_font::BitmapText;
use crate::files::Files;
use crate::hud_ui::{PlayerStats, UiBlocker};
use crate::inv_ui::{
    item_border, page_items, place_item_tile, rgb, spawn_ini_text, spawn_item_grid, stack_text, sync_item_border_glow,
    sync_item_icon, HeldItem, HeldOrigin, InventoryState, BAG_TABS,
};
use crate::item_hover::{
    is_not_useable, popup_position, put_down_cell, DropPreview, CELL_MOUSE_OVER, CELL_NOT_USEABLE,
};
use crate::p0_ui::{P0State, SplitPrompt};
use crate::store_box_layout::{
    turn_page, BoxBtn, MoneyMove, MoneyPrompt, Rect4, BOX_H, BOX_IMG, BOX_W, INPUT_BORDER_RGB, INPUT_FONT, INPUT_RECT,
    INPUT_RGB, MONEY_H, MONEY_IMG, MONEY_RECT, MONEY_W, PAGE_COUNT, PAGE_NAMES, PAGE_RECT, POINTS_IMG, POINTS_TITLE,
    TEXT_FONT, TEXT_RGB, TITLE_RECT, TITLE_RGB,
};
use crate::ui_manager::{UiLayer, UiLayoutMetrics, UiPointerState, UiSurface, UiSurfaceKind};
use crate::window_drag::{MovableWindow, MovedWindows};
use crate::{Form, Net};

#[derive(Component)]
pub struct StoreBoxPanelRoot;

#[derive(Component)]
pub struct MoneyBoxRoot {
    money: Option<Handle<Image>>,
    points: Option<Handle<Image>>,
}

#[derive(Component)]
pub struct BoxCell(pub u8, pub u8);

/// Grid tile `k` of the shown page: the chest item `page_items(..)[k]`.
#[derive(Component)]
pub struct BoxTile(pub usize);

#[derive(Component)]
pub struct BoxIcon(pub usize);

#[derive(Component, Clone, Copy)]
pub enum BoxText {
    Money,
    Page,
    Amount,
    /// The art of the money box has its title drawn in; the one for points has not.
    Title,
    Count(usize),
}

/// The part of a button that takes the mouse.
#[derive(Component)]
pub struct BoxBtnArea(pub BoxBtn);

#[derive(Component)]
pub struct BoxBtnArt {
    btn: BoxBtn,
    frames: Vec<Handle<Image>>,
}

fn window_root(size: (f32, f32), image: Option<Handle<Image>>) -> (Node, ImageNode) {
    (
        Node {
            position_type: PositionType::Absolute,
            width: Val::Px(size.0 * SCALE),
            height: Val::Px(size.1 * SCALE),
            display: Display::None,
            ..default()
        },
        image.map(ImageNode::new).unwrap_or_else(|| ImageNode::solid_color(Color::srgba(0.11, 0.11, 0.10, 0.96))),
    )
}

fn spawn_button(w: &mut ChildSpawnerCommands, files: &Files, images: &mut Assets<Image>, btn: BoxBtn) {
    let spec = btn.spec();
    let frames = crate::ui::load_spr_frames(files, images, spec.path);
    let art = files.spr(spec.path).map_or((spec.w, spec.h), |s| (s.width as f32, s.height as f32));
    w.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(spec.left * SCALE),
            top: Val::Px(spec.top * SCALE),
            width: Val::Px(spec.w * SCALE),
            height: Val::Px(spec.h * SCALE),
            ..default()
        },
        BoxBtnArea(btn),
    ))
    .with_children(|area| {
        area.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(art.0 * SCALE),
                height: Val::Px(art.1 * SCALE),
                ..default()
            },
            frames.first().cloned().map(ImageNode::new).unwrap_or_default(),
            BoxBtnArt { btn, frames },
        ));
    });
}

pub fn spawn_store_box(commands: &mut Commands, files: &Files, images: &mut Assets<Image>) {
    let chest = crate::ui::load_spr_frame(files, images, BOX_IMG, 0);
    commands
        .spawn((
            window_root((BOX_W, BOX_H), chest),
            GlobalZIndex(UiLayer::DOCK_RIGHT_AUX),
            UiBlocker,
            UiSurface::new(UiSurfaceKind::StoreBoxPanel, UiLayer::DOCK_RIGHT_AUX),
            StoreBoxPanelRoot,
        ))
        .with_children(|w| {
            spawn_item_grid(w, BoxCell, BoxTile, BoxIcon, BoxText::Count);
            spawn_ini_text(w, MONEY_RECT, TEXT_FONT, TEXT_RGB, "", BoxText::Money);
            spawn_ini_text(w, PAGE_RECT, TEXT_FONT, TEXT_RGB, "", BoxText::Page);
            for b in BoxBtn::CHEST {
                spawn_button(w, files, images, b);
            }
        });

    let money = crate::ui::load_spr_frame(files, images, MONEY_IMG, 0);
    let points = crate::ui::load_spr_frame(files, images, POINTS_IMG, 0);
    commands
        .spawn((
            window_root((MONEY_W, MONEY_H), money.clone()),
            GlobalZIndex(UiLayer::MONEY_BOX),
            UiBlocker,
            UiSurface::new(UiSurfaceKind::MoneyModal, UiLayer::MONEY_BOX),
            MoneyBoxRoot { money, points },
        ))
        .with_children(|w| {
            spawn_ini_text(w, TITLE_RECT, INPUT_FONT, TITLE_RGB, "", BoxText::Title);
            spawn_ini_text(w, INPUT_RECT, INPUT_FONT, INPUT_RGB, "", BoxText::Amount);
            for b in BoxBtn::MONEY {
                spawn_button(w, files, images, b);
            }
        });
}

fn cancel_money(p0: &mut P0State, net: &Net) {
    if let Some(cmd) = p0.money_box.take().and_then(|m| m.cancel_command()) {
        let _ = net.tx.send(cmd);
    }
}

fn confirm_money(p0: &mut P0State, net: &Net) {
    if let Some(cmd) = p0.money_box.take().and_then(|m| m.command()) {
        let _ = net.tx.send(cmd);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update_store_box(
    f: Res<Form>,
    keys: Res<ButtonInput<KeyCode>>,
    mut kb: MessageReader<KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    audio: Res<Audio>,
    net: Res<Net>,
    mut p0: ResMut<P0State>,
    mut inv: ResMut<InventoryState>,
    mut pointer: ResMut<UiPointerState>,
    btns: Query<(&BoxBtnArea, &ComputedNode, &UiGlobalTransform)>,
    tiles: Query<(&BoxTile, &ComputedNode, &UiGlobalTransform)>,
    cells: Query<(&BoxCell, &ComputedNode, &UiGlobalTransform)>,
) {
    p0.hovered_box_cell = None;
    p0.hovered_box_uid = None;
    if !f.in_game || !(p0.box_open || p0.money_prompt().is_some()) {
        p0.hovered_box_btn = None;
        p0.money_box = None;
        kb.clear();
        return;
    }

    // `KUiGetMoney` is exclusive: the keys and the mouse go to it only.
    let money_on_top = pointer.allows(UiSurfaceKind::MoneyModal);
    if money_on_top {
        let mut confirm = false;
        for ev in kb.read().filter(|ev| ev.state.is_pressed()) {
            let Some(m) = p0.money_box.as_mut() else { break };
            match &ev.logical_key {
                Key::Enter => confirm = true,
                Key::Backspace => m.backspace(),
                _ => ev.text.iter().flat_map(|t| t.chars()).filter_map(|c| c.to_digit(10)).for_each(|d| m.push_digit(d)),
            }
        }
        if confirm {
            confirm_money(&mut p0, &net);
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
    } else {
        kb.clear();
    }

    let on_chest = pointer.allows(UiSurfaceKind::StoreBoxPanel);
    let under = |cn: &ComputedNode, tf: &UiGlobalTransform| {
        cn.size.x > 0.0 && pointer.cursor_phys.is_some_and(|pt| cn.contains_point(*tf, pt))
    };
    let hot = btns
        .iter()
        .filter(|(b, ..)| if BoxBtn::MONEY.contains(&b.0) { money_on_top } else { on_chest })
        .find(|(_, cn, tf)| under(cn, tf))
        .map(|(b, ..)| b.0);
    if hot.is_some() && hot != p0.hovered_box_btn {
        audio.play_ui(UiSound::OverOutgameBtn);
    }
    p0.hovered_box_btn = hot;
    let page = p0.box_active_tab;
    if on_chest {
        let shown = page_items(&p0.box_items, page);
        let uid = tiles
            .iter()
            .filter(|(_, cn, tf)| under(cn, tf))
            .find_map(|(t, ..)| shown.get(t.0).map(|&i| p0.box_items[i].uid));
        p0.hovered_box_uid = uid;
        p0.hovered_box_cell = cells.iter().find(|(_, cn, tf)| under(cn, tf)).map(|(c, ..)| (c.0, c.1));
    }

    if mouse.just_released(MouseButton::Right) && pointer.allows_right(UiSurfaceKind::StoreBoxPanel) && inv.held.is_none() {
        if let Some(uid) = p0.hovered_box_uid {
            let _ = net.tx.send(format!("box_take {uid}"));
            pointer.consume_right();
            audio.play_ui(UiSound::PickPutItem);
        }
        return;
    }
    if !mouse.just_released(MouseButton::Left) || pointer.left_consumed || !(money_on_top || on_chest) {
        return;
    }

    if let Some(btn) = hot {
        pointer.consume_left();
        audio.play_ui(UiSound::WndOpenClose);
        match btn {
            BoxBtn::Withdraw => p0.money_box = Some(MoneyPrompt::new(MoneyMove::Withdraw, p0.store_cash)),
            BoxBtn::Close => {
                let _ = net.tx.send("box_close".into());
                p0.close_box();
                if inv.held.is_some_and(|h| h.origin == HeldOrigin::StoreBox) {
                    inv.held = None;
                }
            }
            BoxBtn::PrevPage | BoxBtn::NextPage => p0.box_active_tab = turn_page(page, btn == BoxBtn::NextPage),
            BoxBtn::MoneyOk => confirm_money(&mut p0, &net),
            BoxBtn::MoneyCancel => cancel_money(&mut p0, &net),
        }
        return;
    }
    if !on_chest {
        return;
    }

    if let Some(held) = inv.held {
        pointer.consume_left();
        // Between the cells the item stays on the mouse.
        let Some(cell) = p0.hovered_box_cell else { return };
        let (gx, gy) = inv.find_held_item(&p0.box_items).map_or(cell, |it| put_down_cell(it, cell));
        match held.origin {
            // A worn item goes to the bag only, so it stays on the mouse.
            HeldOrigin::Worn => return,
            HeldOrigin::StoreBox => {
                let same_place = p0
                    .box_items
                    .iter()
                    .any(|i| i.uid == held.uid && (i.grid_tab, i.grid_x, i.grid_y) == (page, gx, gy));
                if !same_place {
                    let _ = net.tx.send(format!("box_move {} {page} {gx} {gy}", held.uid));
                }
            }
            HeldOrigin::Bag => {
                let _ = net.tx.send(format!("box_put {} {page} {gx} {gy}", held.uid));
            }
        }
        inv.held = None;
        audio.play_ui(UiSound::PickPutItem);
    } else if let Some(uid) = p0.hovered_box_uid {
        pointer.consume_left();
        let stack = p0.box_items.iter().find(|i| i.uid == uid && (i.genre == 1 || i.genre == 5) && i.count > 1);
        if let Some(it) = stack.filter(|_| keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])) {
            let max_qty = it.count - 1;
            let split = SplitPrompt {
                origin: HeldOrigin::StoreBox,
                uid,
                name: it.name.clone(),
                max_qty,
                input: (it.count / 2).clamp(1, max_qty).to_string(),
            };
            p0.split = Some(split);
            p0.ui_dirty = true;
            audio.play_ui(UiSound::WndOpenClose);
            return;
        }
        inv.held = Some(HeldItem { origin: HeldOrigin::StoreBox, uid });
        audio.play_ui(UiSound::PickPutItem);
    }
}

/// Place of the "Số tiền" box (`KUiGetMoney::Show`): at the money line of the window whose
/// button opened it. The box of a question of the server is in the middle of the screen, and
/// the one for points at the mouse (`KUiGetString::Show`).
fn money_box_place(kind: MoneyMove, cursor: Option<Vec2>, windows: &MovedWindows, m: &UiLayoutMetrics) -> Vec2 {
    let size = Vec2::new(MONEY_W, MONEY_H) * SCALE;
    let (window, (l, t, w, _)): (MovableWindow, Rect4) = match kind {
        MoneyMove::Stat(_) if cursor.is_some() => {
            return popup_position(cursor.unwrap_or_default(), size, Vec2::new(m.win_w, m.win_h));
        }
        MoneyMove::Ask | MoneyMove::Stat(_) => {
            return ((Vec2::new(m.win_w, m.win_h) - size) / 2.0).max(Vec2::ZERO).floor();
        }
        MoneyMove::Deposit => (MovableWindow::Bag, bag_layout::MONEY_RECT),
        MoneyMove::Withdraw => (MovableWindow::Chest, MONEY_RECT),
    };
    let line = windows.place(window, m) + Vec2::new(l + w / 2.0, t) * SCALE;
    popup_position(line, size, Vec2::new(m.win_w, m.win_h))
}

fn show(node: &mut Mut<Node>, on: bool) {
    let want = if on { Display::Flex } else { Display::None };
    if node.display != want {
        node.display = want;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn sync_store_box(
    p0: Res<P0State>,
    inv: Res<InventoryState>,
    stats: Res<PlayerStats>,
    pointer: Res<UiPointerState>,
    layout: Res<UiLayoutMetrics>,
    windows: Res<MovedWindows>,
    mouse: Res<ButtonInput<MouseButton>>,
    files: Res<Files>,
    mut images: ResMut<Assets<Image>>,
    mut icon_cache: Local<HashMap<String, Handle<Image>>>,
    mut roots: ParamSet<(
        Query<&mut Node, With<StoreBoxPanelRoot>>,
        Query<(&MoneyBoxRoot, &mut Node, &mut ImageNode)>,
        Query<(&BoxTile, &mut Node, &mut BackgroundColor, &mut BorderColor, &mut BorderGradient)>,
        Query<(&BoxIcon, &mut Node, &mut ImageNode, &mut Visibility)>,
    )>,
    mut cells: Query<(&BoxCell, &mut BackgroundColor), Without<BoxTile>>,
    mut texts: Query<(&BoxText, &mut BitmapText)>,
    mut btns: Query<(&BoxBtnArt, &mut ImageNode), (Without<BoxIcon>, Without<MoneyBoxRoot>)>,
) {
    for mut node in &mut roots.p0() {
        show(&mut node, p0.box_open);
    }
    let money = p0.money_prompt();
    for (art, mut node, mut img) in &mut roots.p1() {
        let opened = node.display == Display::None;
        show(&mut node, money.is_some());
        let Some(m) = money else { continue };
        let for_points = matches!(m.kind, MoneyMove::Stat(_));
        let picture = if for_points { &art.points } else { &art.money };
        if let Some(h) = picture.as_ref().filter(|h| img.image != **h) {
            img.image = h.clone();
        }
        // The box for points stays where the mouse was.
        if opened || !for_points {
            let at = money_box_place(m.kind, pointer.cursor_logical, &windows, &layout);
            node.left = Val::Px(at.x);
            node.top = Val::Px(at.y);
        }
    }
    if !p0.box_open && money.is_none() {
        return;
    }

    let page = p0.box_active_tab;
    let held_preview = inv.find_held_item(&p0.box_items).zip(p0.hovered_box_cell).map(|(it, cell)| {
        let in_bag = inv.held.is_some_and(|h| h.origin == HeldOrigin::Bag);
        let from = in_bag.then_some((inv.bag.as_slice(), BAG_TABS));
        let mut place = DropPreview::new(it, (&p0.box_items, PAGE_COUNT), page, cell, from);
        place.ok &= inv.held_worn_slot().is_none();
        place
    });
    for (cell, mut bg) in &mut cells {
        bg.0 = held_preview.and_then(|p| p.color_over(cell.0 as usize, cell.1 as usize, 1, 1)).unwrap_or(Color::NONE);
    }

    let shown = page_items(&p0.box_items, page);
    let item = |k: usize| shown.get(k).map(|&i| (i, &p0.box_items[i]));
    for (tile, mut node, mut bg, mut border, glow) in &mut roots.p2() {
        // The carried item is on the mouse, not in its cells.
        let carried = |uid| inv.held == Some(HeldItem { origin: HeldOrigin::StoreBox, uid });
        let Some((idx, it)) = item(tile.0).filter(|(_, it)| !carried(it.uid)) else {
            show(&mut node, false);
            sync_item_border_glow(glow, false);
            continue;
        };
        sync_item_border_glow(glow, it.has_border_glow());
        let (x, y, w, h) = place_item_tile(&mut node, it, idx);
        bg.0 = match held_preview.and_then(|p| p.color_over(x, y, w, h)) {
            Some(c) => c,
            None if p0.hovered_box_uid == Some(it.uid) => CELL_MOUSE_OVER,
            None if is_not_useable(it, &stats) => CELL_NOT_USEABLE,
            None => Color::NONE,
        };
        *border = BorderColor::all(item_border(it));
    }
    for (icon, mut node, mut img, mut vis) in &mut roots.p3() {
        let it = item(icon.0).map(|(_, it)| it);
        sync_item_icon(it, &files, &mut images, &mut icon_cache, &mut node, &mut img, &mut vis);
    }

    for (kind, mut t) in &mut texts {
        t.text = match *kind {
            BoxText::Money => money_text(p0.store_cash as i64),
            BoxText::Page => PAGE_NAMES[page.min(PAGE_COUNT - 1) as usize].into(),
            BoxText::Amount => {
                t.border = rgb(INPUT_BORDER_RGB);
                format!("{}|", money.map_or(0, |m| m.amount))
            }
            BoxText::Title => match money.map(|m| m.kind) {
                Some(MoneyMove::Stat(_)) => POINTS_TITLE.into(),
                _ => String::new(),
            },
            BoxText::Count(k) => item(k).map(|(_, it)| stack_text(it)).unwrap_or_default(),
        };
    }
    let pressed = mouse.pressed(MouseButton::Left);
    for (art, mut img) in &mut btns {
        let frame = btn_frame(&art.btn.spec(), true, p0.hovered_box_btn == Some(art.btn), pressed);
        if let Some(h) = art.frames.get(frame).filter(|h| img.image != **h) {
            img.image = h.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::{keyboard::NativeKeyCode, ButtonState};
    use crate::inv_ui::ClientItem;

    struct Client {
        world: World,
        schedule: Schedule,
        sent: std::sync::mpsc::Receiver<String>,
    }

    /// An open chest with the mouse over a full-size node of `under`.
    fn client(top: UiSurfaceKind, under: impl Bundle) -> Client {
        let mut world = World::new();
        let (tx, sent) = std::sync::mpsc::channel();
        let (_, rx) = std::sync::mpsc::channel();
        world.insert_resource(Net { tx, rx: std::sync::Mutex::new(rx) });
        world.insert_resource(Form { in_game: true, ..Default::default() });
        world.insert_resource(Audio::silent());
        world.insert_resource(P0State { box_open: true, store_cash: 500, ..Default::default() });
        world.init_resource::<InventoryState>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<Messages<KeyboardInput>>();
        world.insert_resource(UiPointerState { cursor_phys: Some(Vec2::ZERO), top_surface: Some(top), ..Default::default() });
        world.spawn((ComputedNode { size: Vec2::splat(10.0), ..ComputedNode::DEFAULT }, UiGlobalTransform::default(), under));
        let mut schedule = Schedule::default();
        schedule.add_systems(update_store_box);
        Client { world, schedule, sent }
    }

    impl Client {
        fn release(&mut self, button: MouseButton) -> Vec<String> {
            let mut mouse = ButtonInput::default();
            mouse.press(button);
            mouse.clear();
            mouse.release(button);
            self.world.insert_resource(mouse);
            self.world.resource_mut::<UiPointerState>().left_consumed = false;
            self.world.resource_mut::<UiPointerState>().right_consumed = false;
            self.schedule.run(&mut self.world);
            self.world.insert_resource(ButtonInput::<MouseButton>::default());
            self.sent.try_iter().collect()
        }

        fn key(&mut self, key: Key, text: Option<&str>) -> Vec<String> {
            let window = Entity::PLACEHOLDER;
            let key_code = KeyCode::Unidentified(NativeKeyCode::Unidentified);
            let text = text.map(Into::into);
            let state = ButtonState::Pressed;
            self.world.write_message(KeyboardInput { key_code, logical_key: key, state, text, repeat: false, window });
            self.schedule.run(&mut self.world);
            self.sent.try_iter().collect()
        }

        fn p0(&mut self) -> Mut<'_, P0State> {
            self.world.resource_mut::<P0State>()
        }
    }

    fn potion(uid: u32, tab: u8, count: u16) -> ClientItem {
        let line = "77 0 1 0 1 1 -1 2 0 5 10 0 80 none sword.spr g0:1:18:25:1:3:2:4 Sword";
        let mut it = ClientItem::parse_fields(&line.split_whitespace().collect::<Vec<_>>()).unwrap();
        (it.uid, it.genre, it.count, it.grid_tab, it.grid_x, it.grid_y) = (uid, 1, count, tab, 0, 0);
        it
    }

    #[test]
    fn withdraw_opens_the_money_box_and_enter_sends_the_amount() {
        let mut c = client(UiSurfaceKind::StoreBoxPanel, BoxBtnArea(BoxBtn::Withdraw));
        assert!(c.release(MouseButton::Left).is_empty(), "the click sends nothing by itself");
        assert_eq!(c.p0().money_box, Some(MoneyPrompt { kind: MoneyMove::Withdraw, amount: 0, max: 500 }));
        c.world.resource_mut::<UiPointerState>().top_surface = Some(UiSurfaceKind::MoneyModal);
        for d in ["4", "x", "2"] {
            assert!(c.key(Key::Character(d.into()), Some(d)).is_empty());
        }
        assert_eq!(c.key(Key::Enter, None), ["box_withdraw 42"]);
        assert!(c.p0().money_box.is_none() && c.p0().box_open);
    }

    #[test]
    fn ok_with_zero_and_cancel_close_the_money_box_and_send_nothing() {
        for (btn, amount) in [(BoxBtn::MoneyOk, 0), (BoxBtn::MoneyCancel, 9)] {
            let mut c = client(UiSurfaceKind::MoneyModal, BoxBtnArea(btn));
            c.p0().money_box = Some(MoneyPrompt { kind: MoneyMove::Deposit, amount, max: 50 });
            assert!(c.release(MouseButton::Left).is_empty(), "{btn:?}");
            assert!(c.p0().money_box.is_none(), "{btn:?}");
        }
    }

    #[test]
    fn a_number_for_the_server_needs_no_chest() {
        let prompt = Some(MoneyPrompt::new(MoneyMove::Ask, 100_000));
        let mut c = client(UiSurfaceKind::MoneyModal, BoxBtnArea(BoxBtn::MoneyCancel));
        c.p0().box_open = false;
        c.p0().money_box = prompt;
        assert!(c.p0().blocks_keyboard());
        c.key(Key::Character("7".into()), Some("7"));
        assert_eq!(c.key(Key::Enter, None), ["dlg_number 7"]);
        assert!(c.p0().money_box.is_none());

        c.p0().money_box = prompt;
        assert_eq!(c.release(MouseButton::Left), ["dialog_close"]);
        assert!(c.p0().money_box.is_none());

        c.p0().money_box = Some(MoneyPrompt::new(MoneyMove::Deposit, 5));
        assert!(!c.p0().blocks_keyboard(), "money needs the open chest");
    }

    #[test]
    fn the_points_box_needs_no_chest_and_sends_one_command() {
        let mut c = client(UiSurfaceKind::MoneyModal, BoxBtnArea(BoxBtn::MoneyCancel));
        c.p0().box_open = false;
        let prompt = Some(MoneyPrompt::new(MoneyMove::Stat("str"), 30));
        c.p0().money_box = prompt;
        assert!(c.p0().blocks_keyboard());
        for d in ["4", "5"] {
            assert!(c.key(Key::Character(d.into()), Some(d)).is_empty());
        }
        assert_eq!(c.key(Key::Enter, None), ["addstat str 30"]);
        assert!(c.key(Key::Enter, None).is_empty());

        c.p0().money_box = prompt;
        c.key(Key::Character("4".into()), Some("4"));
        assert!(c.release(MouseButton::Left).is_empty(), "Hủy bỏ");
        assert!(c.p0().money_box.is_none());
    }

    #[test]
    fn the_chest_does_not_take_a_worn_item() {
        let mut c = client(UiSurfaceKind::StoreBoxPanel, (BoxTile(0), BoxCell(3, 4)));
        let held = Some(HeldItem { origin: HeldOrigin::Worn, uid: 9 });
        c.world.resource_mut::<InventoryState>().held = held;
        assert!(c.release(MouseButton::Left).is_empty());
        assert_eq!(c.world.resource::<InventoryState>().held, held);
    }

    /// `Wnd_SetExclusive`: the chest behind the money box does not take the mouse.
    #[test]
    fn the_chest_is_dead_behind_the_money_box() {
        let mut c = client(UiSurfaceKind::MoneyModal, BoxBtnArea(BoxBtn::Close));
        c.p0().money_box = Some(MoneyPrompt::new(MoneyMove::Deposit, 50));
        assert!(c.release(MouseButton::Left).is_empty());
        assert!(c.p0().box_open && c.p0().money_box.is_some());
    }

    #[test]
    fn close_tells_the_server_and_lets_go_of_a_chest_item() {
        let mut c = client(UiSurfaceKind::StoreBoxPanel, BoxBtnArea(BoxBtn::Close));
        c.world.resource_mut::<InventoryState>().held = Some(HeldItem { origin: HeldOrigin::StoreBox, uid: 1 });
        assert_eq!(c.release(MouseButton::Left), ["box_close"]);
        assert!(!c.p0().box_open);
        assert!(c.world.resource::<InventoryState>().held.is_none());
    }

    #[test]
    fn items_are_taken_split_and_moved_on_the_shown_page_only() {
        let mut c = client(UiSurfaceKind::StoreBoxPanel, (BoxTile(0), BoxCell(3, 4)));
        c.p0().box_items = vec![potion(1, 0, 1), potion(2, 1, 6)];
        c.p0().box_active_tab = 1;
        assert_eq!(c.release(MouseButton::Right), ["box_take 2"]);

        assert!(c.release(MouseButton::Left).is_empty());
        let held = c.world.resource::<InventoryState>().held;
        assert_eq!(held, Some(HeldItem { origin: HeldOrigin::StoreBox, uid: 2 }));
        let sent = c.release(MouseButton::Left);
        assert!(sent.len() == 1 && sent[0].starts_with("box_move 2 1 "), "{sent:?}");

        c.world.resource_mut::<InventoryState>().held = Some(HeldItem { origin: HeldOrigin::Bag, uid: 9 });
        assert_eq!(c.release(MouseButton::Left), ["box_put 9 1 3 4"]);

        c.world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ShiftLeft);
        assert!(c.release(MouseButton::Left).is_empty());
        assert!(c.p0().split.as_ref().is_some_and(|s| s.uid == 2 && s.max_qty == 5));
        assert!(c.world.resource::<InventoryState>().held.is_none());
    }

    /// The window is spawned once, so every change of the state must reach its nodes.
    #[test]
    fn the_window_follows_the_state() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/client");
        if !root.is_dir() {
            return;
        }
        let mut world = World::new();
        world.insert_resource(Files::scan(&root));
        world.init_resource::<Assets<Image>>();
        world.init_resource::<P0State>();
        world.init_resource::<InventoryState>();
        world.init_resource::<UiLayoutMetrics>();
        world.init_resource::<MovedWindows>();
        world.init_resource::<PlayerStats>();
        world.init_resource::<UiPointerState>();
        world.init_resource::<ButtonInput<MouseButton>>();
        let mut setup = Schedule::default();
        setup.add_systems(|mut c: Commands, f: Res<Files>, mut i: ResMut<Assets<Image>>| spawn_store_box(&mut c, &f, &mut i));
        setup.run(&mut world);
        let mut sync = Schedule::default();
        sync.add_systems(sync_store_box);

        fn shown<M: Component>(world: &mut World) -> usize {
            world.query_filtered::<&Node, With<M>>().iter(world).filter(|n| n.display != Display::None).count()
        }
        fn text(world: &mut World, want: fn(&BoxText) -> bool) -> String {
            world.query::<(&BoxText, &BitmapText)>().iter(world).find(|(k, _)| want(k)).unwrap().1.text.clone()
        }
        sync.run(&mut world);
        assert_eq!((shown::<StoreBoxPanelRoot>(&mut world), shown::<MoneyBoxRoot>(&mut world)), (0, 0));

        {
            let mut p0 = world.resource_mut::<P0State>();
            p0.box_open = true;
            p0.store_cash = 12345;
            p0.box_items = vec![potion(1, 0, 1), potion(2, 0, 3), potion(3, 2, 1)];
        }
        sync.run(&mut world);
        assert_eq!((shown::<StoreBoxPanelRoot>(&mut world), shown::<BoxTile>(&mut world)), (1, 2));
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Money)), "1 vạn 2345 lượng");
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Page)), "Rương chứa đồ");
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Count(1))), "x3");

        {
            let mut p0 = world.resource_mut::<P0State>();
            (p0.box_items[0].genre, p0.box_items[0].req_level) = (0, 5);
        }
        let red = |world: &mut World| {
            world.query::<(&BoxTile, &BackgroundColor)>().iter(world).filter(|(_, bg)| bg.0 == CELL_NOT_USEABLE).count()
        };
        world.resource_mut::<PlayerStats>().level = 4;
        sync.run(&mut world);
        assert_eq!(red(&mut world), 1);
        world.resource_mut::<PlayerStats>().level = 5;
        sync.run(&mut world);
        assert_eq!(red(&mut world), 0);

        world.resource_mut::<InventoryState>().held = Some(HeldItem { origin: HeldOrigin::StoreBox, uid: 1 });
        sync.run(&mut world);
        assert_eq!(shown::<BoxTile>(&mut world), 1, "the carried item leaves its cells");

        world.resource_mut::<P0State>().box_active_tab = 2;
        world.resource_mut::<P0State>().money_box = Some(MoneyPrompt { kind: MoneyMove::Deposit, amount: 70, max: 90 });
        sync.run(&mut world);
        assert_eq!((shown::<BoxTile>(&mut world), shown::<MoneyBoxRoot>(&mut world)), (1, 1));
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Page)), "Rương mở rộng 2");
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Amount)), "70|");

        world.resource_mut::<P0State>().close_box();
        sync.run(&mut world);
        assert_eq!((shown::<StoreBoxPanelRoot>(&mut world), shown::<MoneyBoxRoot>(&mut world)), (0, 0));

        world.resource_mut::<P0State>().money_box = Some(MoneyPrompt { kind: MoneyMove::Ask, amount: 8, max: 9 });
        sync.run(&mut world);
        assert_eq!((shown::<StoreBoxPanelRoot>(&mut world), shown::<MoneyBoxRoot>(&mut world)), (0, 1));
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Amount)), "8|");
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Title)), "");
        let picture = |world: &mut World| world.query::<(&MoneyBoxRoot, &ImageNode)>().single(world).unwrap().1.image.clone();
        let money = picture(&mut world);

        world.resource_mut::<P0State>().money_box = None;
        sync.run(&mut world);
        world.resource_mut::<P0State>().money_box = Some(MoneyPrompt::new(MoneyMove::Stat("str"), 9));
        world.resource_mut::<UiPointerState>().cursor_logical = Some(Vec2::new(300.0, 50.0));
        let left = |world: &mut World| world.query_filtered::<&Node, With<MoneyBoxRoot>>().single(world).unwrap().left;
        sync.run(&mut world);
        assert_eq!(text(&mut world, |k| matches!(k, BoxText::Title)), "Nhập số điểm");
        assert_ne!(picture(&mut world), money);
        let opened_at = left(&mut world);
        world.resource_mut::<UiPointerState>().cursor_logical = Some(Vec2::new(500.0, 50.0));
        sync.run(&mut world);
        assert_eq!(left(&mut world), opened_at, "the box does not follow the mouse");
    }
}
