//! `Dropdown` / `DropdownMenu` 的行为测试:回放指针与按键,时间由测试时钟推进。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _, KeyDownEvent, KeyUpEvent,
    Keystroke, Modifiers, MouseButton, ParentElement as _, Pixels, Render, Role, SharedString,
    Styled as _, TestAppContext, VisualTestContext, Window, div, point, px,
};
use zerx_ui_gpui::MenuItem;
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<String>>>;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.run_until_parked();
    cx
}

fn frame(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        frame(cx, 100);
    }
}

fn element(cx: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
    cx.update(|window, _| find(window, &[], &id.into()).expect("元素应当在画面上"))
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(selector)
}

fn focused(cx: &mut VisualTestContext, id: &'static str) -> bool {
    element(cx, id).focused() == Some(true)
}

fn hover(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
}

fn mouse_down(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    hover(cx, at);
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

fn mouse_up(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

fn click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    mouse_down(cx, at);
    mouse_up(cx, at);
}

fn keys(cx: &mut VisualTestContext, keystrokes: &str) {
    cx.simulate_keystrokes(keystrokes);
    cx.run_until_parked();
}

/// Enter 与 Space 的点击在松开时触发,要成对发送。
fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    cx.run_until_parked();
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    part(cx, "zx-menu-panel").is_some()
}

fn item(log: &Log, value: &'static str) -> MenuItem {
    let log = log.clone();
    MenuItem::new(value).on_select(move |_, _| log.borrow_mut().push(value.to_owned()))
}

/// 一个按钮菜单:Edit、Move(禁用)、Archive、子菜单 Share、Delete。
fn actions(log: &Log, changes: &Rc<RefCell<Vec<bool>>>) -> AnyElement {
    let changes = changes.clone();
    DropdownMenu::new("menu")
        .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
        .child(DropdownTrigger::new(Button::new("trigger").text("Open")))
        .child(
            DropdownContent::new()
                .child(item(log, "Edit"))
                .child(item(log, "Move").disabled(true))
                .child(item(log, "Archive"))
                .child(
                    DropdownSub::new()
                        .child(DropdownSubTrigger::new("Share"))
                        .child(
                            DropdownSubContent::new()
                                .child(item(log, "Link"))
                                .child(item(log, "Email")),
                        ),
                )
                .child(item(log, "Delete").destructive(true)),
        )
        .into_any_element()
}

fn menu(cx: &mut TestAppContext) -> (&mut VisualTestContext, Log, Rc<RefCell<Vec<bool>>>) {
    let log = Log::default();
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = open(cx, {
        let (log, changes) = (log.clone(), changes.clone());
        move |_, _| actions(&log, &changes)
    });
    (cx, log, changes)
}

fn open_with_keyboard(cx: &mut VisualTestContext, key: &str) {
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    keys(cx, key);
    settle(cx);
}

#[gpui::test]
fn dropdown_open_on_pointerdown_and_focuses_first_row(cx: &mut TestAppContext) {
    let (cx, _, changes) = menu(cx);
    let trigger = element(cx, "trigger").bounds().center();
    mouse_down(cx, trigger);
    assert!(is_open(cx), "按下当帧打开");
    assert_eq!(changes.borrow().as_slice(), [true]);
    mouse_up(cx, trigger);
    settle(cx);
    assert!(focused(cx, "Edit"));
    assert_eq!(element(cx, "trigger").expanded(), Some(true));
    // 再按 trigger 关闭,焦点回到它。
    mouse_down(cx, trigger);
    mouse_up(cx, trigger);
    settle(cx);
    assert!(!is_open(cx));
    assert!(focused(cx, "trigger"));
    assert_eq!(changes.borrow().as_slice(), [true, false]);
}

#[gpui::test]
fn dropdown_keyboard_only_walkthrough(cx: &mut TestAppContext) {
    let (cx, log, _) = menu(cx);
    open_with_keyboard(cx, "down");
    assert!(focused(cx, "Edit"));
    keys(cx, "down");
    assert!(focused(cx, "Archive"), "跳过禁用行");
    keys(cx, "end");
    assert!(focused(cx, "Delete"));
    keys(cx, "down");
    assert!(focused(cx, "Edit"), "首尾相接");
    keys(cx, "up");
    assert!(focused(cx, "Delete"));
    keys(cx, "escape");
    settle(cx);
    assert!(!is_open(cx));
    assert!(focused(cx, "trigger"));

    keys(cx, "up");
    settle(cx);
    assert!(focused(cx, "Delete"), "ArrowUp 打开并聚焦末行");
    press(cx, "enter");
    settle(cx);
    assert_eq!(log.borrow().as_slice(), ["Delete"]);
    assert!(!is_open(cx));
    assert!(focused(cx, "trigger"));
}

#[gpui::test]
fn dropdown_tab_closes_and_moves_on(cx: &mut TestAppContext) {
    let (cx, _, _) = menu(cx);
    open_with_keyboard(cx, "down");
    keys(cx, "tab");
    settle(cx);
    assert!(!is_open(cx));
}

#[gpui::test]
fn dropdown_press_drag_release(cx: &mut TestAppContext) {
    let (cx, log, _) = menu(cx);
    let trigger = element(cx, "trigger").bounds().center();
    mouse_down(cx, trigger);
    frame(cx, 250);
    let archive = element(cx, "Archive").bounds().center();
    cx.simulate_mouse_move(archive, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    mouse_up(cx, archive);
    settle(cx);
    assert_eq!(log.borrow().as_slice(), ["Archive"]);
    assert!(!is_open(cx));
}

#[gpui::test]
fn dropdown_quick_release_on_row_does_not_select(cx: &mut TestAppContext) {
    let (cx, log, _) = menu(cx);
    let trigger = element(cx, "trigger").bounds().center();
    mouse_down(cx, trigger);
    frame(cx, 100);
    let archive = element(cx, "Archive").bounds().center();
    cx.simulate_mouse_move(archive, Some(MouseButton::Left), Modifiers::default());
    mouse_up(cx, archive);
    settle(cx);
    assert!(log.borrow().is_empty());
    assert!(is_open(cx));
}

#[gpui::test]
fn dropdown_drag_out_cancels(cx: &mut TestAppContext) {
    let (cx, log, _) = menu(cx);
    let trigger = element(cx, "trigger").bounds().center();
    mouse_down(cx, trigger);
    frame(cx, 250);
    let outside = point(px(900.), px(700.));
    cx.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::default());
    mouse_up(cx, outside);
    settle(cx);
    assert!(log.borrow().is_empty());
    assert!(!is_open(cx));
}

#[gpui::test]
fn dropdown_outside_press_closes(cx: &mut TestAppContext) {
    let (cx, _, changes) = menu(cx);
    open_with_keyboard(cx, "down");
    click(cx, point(px(900.), px(700.)));
    settle(cx);
    assert!(!is_open(cx));
    assert!(!focused(cx, "trigger"), "点外部时焦点不抢回来");
    assert_eq!(changes.borrow().as_slice(), [true, false]);
}

#[gpui::test]
fn dropdown_disabled_row_ignores_click(cx: &mut TestAppContext) {
    let (cx, log, _) = menu(cx);
    open_with_keyboard(cx, "down");
    assert_eq!(element(cx, "Move").disabled(), Some(true));
    let at = element(cx, "Move").bounds().center();
    click(cx, at);
    settle(cx);
    assert!(log.borrow().is_empty());
    assert!(is_open(cx));
}

#[gpui::test]
fn dropdown_typeahead_500ms(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        DropdownMenu::new("menu")
            .child(DropdownTrigger::new(Button::new("trigger").text("Open")))
            .child(
                DropdownContent::new()
                    .child(MenuItem::new("Apple"))
                    .child(MenuItem::new("Banana"))
                    .child(MenuItem::new("Blueberry")),
            )
            .into_any_element()
    });
    open_with_keyboard(cx, "down");
    keys(cx, "b");
    assert!(focused(cx, "Banana"));
    keys(cx, "b");
    assert!(focused(cx, "Blueberry"), "同一字母轮换");
    frame(cx, 600);
    keys(cx, "a");
    assert!(focused(cx, "Apple"), "超过 500ms 重新开始");
}

#[gpui::test]
fn dropdown_submenu_keyboard(cx: &mut TestAppContext) {
    let (cx, _, _) = menu(cx);
    open_with_keyboard(cx, "down");
    keys(cx, "down down");
    assert!(focused(cx, "Share"));
    assert_eq!(element(cx, "Share").expanded(), Some(false));
    keys(cx, "right");
    settle(cx);
    assert!(focused(cx, "Link"));
    assert_eq!(element(cx, "Share").expanded(), Some(true));
    keys(cx, "left");
    settle(cx);
    assert!(focused(cx, "Share"));
    assert_eq!(element(cx, "Share").expanded(), Some(false));
    keys(cx, "right");
    settle(cx);
    keys(cx, "escape");
    settle(cx);
    assert!(focused(cx, "Share"), "Escape 只关子菜单");
    assert!(is_open(cx));
}

#[gpui::test]
fn dropdown_submenu_opens_after_resting(cx: &mut TestAppContext) {
    let (cx, _, _) = menu(cx);
    open_with_keyboard(cx, "down");
    let share = element(cx, "Share").bounds().center();
    hover(cx, share);
    frame(cx, 50);
    assert_eq!(element(cx, "Share").expanded(), Some(false));
    frame(cx, 60);
    settle(cx);
    assert_eq!(element(cx, "Share").expanded(), Some(true));
    let link = element(cx, "Link").bounds();
    let row = element(cx, "Share").bounds();
    assert_eq!(link.top(), row.top(), "首行与触发行齐平");
    assert!(focused(cx, "Share"), "悬停打开时焦点留在父菜单");
}

#[gpui::test]
fn dropdown_safe_area_holds_diagonal_then_closes_when_stopped(cx: &mut TestAppContext) {
    let (cx, _, _) = menu(cx);
    open_with_keyboard(cx, "down");
    let row = element(cx, "Share").bounds();
    hover(cx, row.center());
    frame(cx, 110);
    settle(cx);
    let link = element(cx, "Link").bounds();
    // 斜着穿过下一行走向子菜单。
    let delete = element(cx, "Delete").bounds();
    let from = point(row.right() - px(40.), row.center().y);
    let mid = point(
        from.x + (link.left() - from.x) * 0.3,
        delete.top() + px(2.),
    );
    hover(cx, from);
    frame(cx, 16);
    hover(cx, mid);
    assert_eq!(element(cx, "Share").expanded(), Some(true));
    // 停住超过 40ms 就按普通移动处理。
    frame(cx, 60);
    settle(cx);
    assert_eq!(element(cx, "Share").expanded(), Some(false));
}

#[gpui::test]
fn dropdown_multiple_stays_open(cx: &mut TestAppContext) {
    let picked = Rc::new(RefCell::new(vec![SharedString::from("Name")]));
    let cx = open(cx, {
        let picked = picked.clone();
        move |_, _| {
            let rows = ["Name", "Status", "Owner"].map(|column| {
                let picked = picked.clone();
                let checked = picked.borrow().iter().any(|other| *other == column);
                MenuItem::new(column)
                    .checked(checked)
                    .on_select(move |window, _| {
                        picked.borrow_mut().push(column.into());
                        window.refresh();
                    })
            });
            DropdownMenu::new("menu")
                .child(DropdownTrigger::new(Button::new("trigger").text("Columns")))
                .child(DropdownContent::new().multiple(true).children(rows))
                .into_any_element()
        }
    });
    open_with_keyboard(cx, "down");
    assert_eq!(element(cx, "Name").role(), Some(Role::MenuItemCheckBox));
    assert_eq!(element(cx, "Name").checked(), Some(true));
    let width = element(cx, "Status").bounds().size.width;
    let at = element(cx, "Status").bounds().center();
    click(cx, at);
    settle(cx);
    assert!(is_open(cx));
    assert_eq!(element(cx, "Status").checked(), Some(true));
    assert_eq!(element(cx, "Status").bounds().size.width, width);
}

#[gpui::test]
fn dropdown_reopen_during_exit_and_toggle_5x(cx: &mut TestAppContext) {
    let (cx, _, changes) = menu(cx);
    let trigger = element(cx, "trigger").bounds().center();
    for _ in 0..5 {
        click(cx, trigger);
        frame(cx, 20);
    }
    settle(cx);
    assert!(is_open(cx), "以最后一次输入为准");
    assert!(focused(cx, "Edit"));
    assert_eq!(changes.borrow().len(), 5);
    click(cx, trigger);
    frame(cx, 30);
    assert!(is_open(cx), "退场播完才卸载");
    click(cx, trigger);
    settle(cx);
    assert!(is_open(cx));
    assert!(focused(cx, "Edit"));
}

#[gpui::test]
fn dropdown_hover_opens_preview_without_focus(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            DropdownMenu::new("menu")
                .child(
                    DropdownTrigger::new(Button::new("trigger").text("Open")).open_on_hover(true),
                )
                .child(DropdownContent::new().child(item(&log, "Edit")))
                .into_any_element()
        }
    });
    let trigger = element(cx, "trigger").bounds().center();
    hover(cx, trigger);
    frame(cx, 110);
    assert!(is_open(cx));
    assert!(!focused(cx, "Edit"), "预览不移动焦点");
    settle(cx);
    hover(cx, point(px(900.), px(700.)));
    settle(cx);
    assert!(!is_open(cx));
}

/// 带受控过滤的搜索菜单。
fn countries(query: &Rc<RefCell<SharedString>>, log: &Log) -> AnyElement {
    let text = query.borrow().clone();
    let names = ["Argentina", "Brazil", "Canada"];
    let matches = filter_by_query(&names, &text, |name| name);
    let empty = matches.is_empty();
    let query = query.clone();
    DropdownMenu::new("menu")
        .child(DropdownTrigger::new(Button::new("trigger").text("Country")))
        .child(
            DropdownContent::new()
                .child(DropdownSearch::new().value(text).on_value_change(
                    move |value, window, _| {
                        *query.borrow_mut() = value.to_owned().into();
                        window.refresh();
                    },
                ))
                .children(matches.into_iter().map(|&name| item(log, name)))
                .children(empty.then(|| DropdownEmpty::new("No countries found"))),
        )
        .into_any_element()
}

fn searchable(
    cx: &mut TestAppContext,
) -> (&mut VisualTestContext, Rc<RefCell<SharedString>>, Log) {
    let query = Rc::new(RefCell::new(SharedString::default()));
    let log = Log::default();
    let cx = open(cx, {
        let (query, log) = (query.clone(), log.clone());
        move |_, _| countries(&query, &log)
    });
    (cx, query, log)
}

#[gpui::test]
fn dropdown_search_keys_ring(cx: &mut TestAppContext) {
    let (cx, query, log) = searchable(cx);
    open_with_keyboard(cx, "down");
    assert!(!focused(cx, "Argentina"), "焦点在搜索框");
    press(cx, "enter");
    assert!(log.borrow().is_empty(), "框里回车什么也不选");
    assert!(is_open(cx));
    keys(cx, "up");
    assert!(focused(cx, "Canada"));
    keys(cx, "down");
    assert!(!focused(cx, "Canada"), "末行再往下回到框内");
    keys(cx, "down");
    assert!(focused(cx, "Argentina"));
    keys(cx, "r");
    settle(cx);
    assert_eq!(query.borrow().as_ref(), "r");
    cx.simulate_input("az");
    settle(cx);
    assert_eq!(query.borrow().as_ref(), "raz");
}

#[gpui::test]
fn dropdown_empty_keeps_height_and_resets_on_reopen(cx: &mut TestAppContext) {
    let (cx, query, _) = searchable(cx);
    open_with_keyboard(cx, "down");
    let full = part(cx, "zx-menu-panel").unwrap().size.height;
    cx.simulate_input("q");
    settle(cx);
    assert!(part(cx, "zx-menu-empty").is_some());
    assert_eq!(part(cx, "zx-menu-panel").unwrap().size.height, full);
    keys(cx, "escape");
    settle(cx);
    assert!(!is_open(cx));
    assert_eq!(query.borrow().as_ref(), "", "关闭时清空查询");

    // 保持的是最后一次有结果时的高度:"z" 只匹配 Brazil,"zz" 什么都不匹配。
    open_with_keyboard(cx, "down");
    assert_eq!(part(cx, "zx-menu-panel").unwrap().size.height, full);
    cx.simulate_input("z");
    settle(cx);
    let narrowed = part(cx, "zx-menu-panel").unwrap().size.height;
    assert!(narrowed < full);
    cx.simulate_input("z");
    settle(cx);
    assert!(part(cx, "zx-menu-empty").is_some());
    assert_eq!(part(cx, "zx-menu-panel").unwrap().size.height, narrowed);
}

#[gpui::test]
fn dropdown_scroll_into_view_keeps_padding(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        let rows = (0..30).map(|i| MenuItem::new(format!("Row {i}")));
        DropdownMenu::new("menu")
            .child(DropdownTrigger::new(Button::new("trigger").text("Open")))
            .child(DropdownContent::new().children(rows))
            .into_any_element()
    });
    open_with_keyboard(cx, "down");
    let panel = part(cx, "zx-menu-panel").unwrap();
    assert!(panel.size.height <= px(480.));
    for _ in 0..15 {
        keys(cx, "down");
        frame(cx, 16);
    }
    let row = part(cx, "zx-menu-row-Row 15").unwrap();
    assert!(row.bottom() <= panel.bottom() - px(31.), "停在渐隐区之外");
}

#[gpui::test]
fn dropdown_reduced_motion_opens_in_place(cx: &mut TestAppContext) {
    let (cx, _, _) = menu(cx);
    cx.update(|_, cx| ZxTheme::set_reduced_motion(Some(true), cx));
    cx.run_until_parked();
    cx.update(|window, cx| window.focus_next(cx));
    keys(cx, "down");
    frame(cx, 16);
    let first = part(cx, "zx-menu-panel").unwrap();
    settle(cx);
    assert_eq!(part(cx, "zx-menu-panel").unwrap(), first, "没有位移");
}

#[gpui::test]
fn dropdown_inline_roving_focus(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new("Board"));
    let cx = open(cx, {
        let selected = selected.clone();
        move |_, _| {
            let rows = ["List", "Board", "Calendar"].map(|view| {
                let chosen = selected.clone();
                MenuItem::new(view)
                    .checked(selected.get() == view)
                    .on_select(move |window, _| {
                        chosen.set(view);
                        window.refresh();
                    })
            });
            Dropdown::new("views")
                .aria_label("View")
                .children(rows)
                .into_any_element()
        }
    });
    assert_eq!(element(cx, "Board").role(), Some(Role::MenuItemRadio));
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    assert!(focused(cx, "Board"), "唯一的 Tab 停靠点是选中行");
    keys(cx, "down");
    assert!(focused(cx, "Calendar"));
    keys(cx, "right");
    assert!(focused(cx, "List"));
    press(cx, "space");
    settle(cx);
    assert_eq!(selected.get(), "List");
    assert_eq!(element(cx, "List").checked(), Some(true));
}
