//! `Sidebar` 的行为测试:开合与快捷键、拖动条、peek、抽屉、菜单键盘与分组。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::LayoutDirection;
use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _, KeyDownEvent, KeyUpEvent,
    Keystroke, Modifiers, MouseButton, ParentElement as _, Pixels, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<String>>>;
type Build = Box<dyn Fn(Log, &mut Window, &mut App) -> AnyElement>;

struct Host(Build, Log);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .child((self.0)(self.1.clone(), window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(Log, &mut Window, &mut App) -> AnyElement + 'static,
) -> (&mut VisualTestContext, Log) {
    let log = Log::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        move |_, _| Host(Box::new(build), log)
    });
    cx.simulate_resize(size(px(1000.), px(600.)));
    settle(cx);
    (cx, log)
}

fn advance(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..60 {
        advance(cx, 16);
    }
}

#[track_caller]
fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} 应当在画面上"))
}

fn width(cx: &mut VisualTestContext, selector: &'static str) -> f32 {
    f32::from(bounds(cx, selector).size.width)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    settle(cx);
}

fn move_to(cx: &mut VisualTestContext, x: f32, y: f32) {
    cx.simulate_mouse_move(point(px(x), px(y)), None, Modifiers::default());
    cx.run_until_parked();
}

fn tab(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
}

fn note(log: &Log, text: impl Into<String>) -> impl Fn(&mut Window, &mut App) + 'static {
    let (log, text) = (log.clone(), text.into());
    move |_, _| log.borrow_mut().push(text.clone())
}

fn menu(log: &Log) -> SidebarMenu {
    SidebarMenu::new("pages")
        .child(
            SidebarMenuItem::new(
                SidebarMenuButton::new("Home")
                    .icon(Glyph::Search)
                    .active(true)
                    .on_click(note(log, "home")),
            )
            .action(SidebarAction::new("Options", Glyph::Dots).on_click(note(log, "options"))),
        )
        .child(SidebarMenuItem::new(
            SidebarMenuButton::new("Off")
                .disabled(true)
                .on_click(note(log, "off")),
        ))
        .child(
            SidebarMenuItem::new(
                SidebarMenuButton::new("Inbox")
                    .icon(Glyph::File)
                    .on_click(note(log, "inbox")),
            )
            .badge("12"),
        )
}

fn group(log: &Log) -> SidebarGroup {
    let log_open = log.clone();
    SidebarGroup::new("platform")
        .label("Platform")
        .collapsible(true)
        .on_open_change(move |open, _, _| log_open.borrow_mut().push(format!("group={open}")))
        .action(SidebarAction::new("New", Glyph::Plus))
        .child(menu(log))
}

fn sidebar(log: &Log) -> Sidebar {
    Sidebar::new()
        .child(
            SidebarHeader::new().child(
                SidebarBar::new()
                    .child(SidebarInput::new("search").placeholder("Search"))
                    .child(SidebarAction::new("Find", Glyph::Search)),
            ),
        )
        .child(SidebarContent::new("content").child(group(log)))
}

fn provider(log: &Log) -> SidebarProvider {
    let open = log.clone();
    SidebarProvider::new("app")
        .mobile_breakpoint(px(0.))
        .h(px(600.))
        .on_open_change(move |value, _, _| open.borrow_mut().push(format!("open={value}")))
        .sidebar(sidebar(log))
        .child(
            SidebarInset::new().child(SidebarTopbar::new().child(SidebarTrigger::new("trigger"))),
        )
}

fn basic(log: Log, _: &mut Window, _: &mut App) -> AnyElement {
    provider(&log).into_any_element()
}

#[gpui::test]
fn sidebar_trigger_reflows_inset_and_reports_changes(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, basic);
    assert_eq!(width(cx, "zx-sidebar"), 256.);
    assert_eq!(f32::from(bounds(cx, "zx-sidebar-inset").origin.x), 256.);
    click(cx, "zx-sidebar-trigger");
    assert_eq!(width(cx, "zx-sidebar"), 0.);
    assert_eq!(f32::from(bounds(cx, "zx-sidebar-inset").origin.x), 0.);
    assert_eq!(width(cx, "zx-sidebar-inset"), 1000.);
    click(cx, "zx-sidebar-trigger");
    assert_eq!(width(cx, "zx-sidebar"), 256.);
    assert_eq!(log.borrow().as_slice(), ["open=false", "open=true"]);
}

#[gpui::test]
fn sidebar_controlled_open_only_reports(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| provider(&log).open(true).into_any_element());
    click(cx, "zx-sidebar-trigger");
    assert_eq!(log.borrow().as_slice(), ["open=false"]);
    assert_eq!(width(cx, "zx-sidebar"), 256.);
}

#[gpui::test]
fn sidebar_rapid_toggle_ends_on_last_input(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, basic);
    for _ in 0..3 {
        let keystroke = Keystroke::parse("[").unwrap();
        cx.simulate_event(KeyDownEvent {
            keystroke,
            is_held: false,
            prefer_character_input: false,
        });
        advance(cx, 30);
    }
    settle(cx);
    assert_eq!(width(cx, "zx-sidebar"), 0.);
}

#[gpui::test]
fn sidebar_reduced_motion_snaps(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, basic);
    cx.update(|_, cx| cx.set_reduce_motion(true));
    press(cx, "[");
    cx.simulate_keystrokes("[");
    cx.run_until_parked();
    advance(cx, 16);
    assert_eq!(width(cx, "zx-sidebar"), 256.);
}

#[gpui::test]
fn sidebar_shortcut_guards(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, basic);
    press(cx, "cmd-[");
    press(cx, "ctrl-[");
    press(cx, "]");
    assert!(log.borrow().is_empty(), "带修饰键或另一侧的键不响应");
    // 焦点在输入框里时是打字。
    click(cx, "zx-sidebar-input");
    press(cx, "[");
    assert!(log.borrow().is_empty());
    assert_eq!(width(cx, "zx-sidebar"), 256.);
}

#[gpui::test]
fn sidebar_shortcut_picks_one_provider(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        let inner_log = log.clone();
        let inner = SidebarProvider::new("inner")
            .mobile_breakpoint(px(0.))
            .h(px(300.))
            .on_open_change(move |value, _, _| {
                inner_log.borrow_mut().push(format!("inner={value}"))
            })
            .sidebar(
                Sidebar::new().child(
                    SidebarContent::new("nav").child(
                        SidebarGroup::new("g").child(
                            SidebarMenu::new("m").child(SidebarMenuItem::new(
                                SidebarMenuButton::new("Nested"),
                            )),
                        ),
                    ),
                ),
            )
            .child(SidebarInset::new());
        let outer_log = log.clone();
        SidebarProvider::new("outer")
            .mobile_breakpoint(px(0.))
            .h(px(600.))
            .on_open_change(move |value, _, _| {
                outer_log.borrow_mut().push(format!("outer={value}"))
            })
            .sidebar(Sidebar::new())
            .child(SidebarInset::new().child(inner))
            .into_any_element()
    });
    // 焦点不在任何 Provider 里:只有最外层响应。
    press(cx, "[");
    assert_eq!(log.borrow().as_slice(), ["outer=false"]);
    log.borrow_mut().clear();
    // 焦点在里层:只有里层响应。
    click(cx, "zx-sidebar-row-Nested");
    press(cx, "[");
    assert_eq!(log.borrow().as_slice(), ["inner=false"]);
}

#[gpui::test]
fn sidebar_rail_click_toggles_and_small_move_is_a_click(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, basic);
    click(cx, "zx-sidebar-rail");
    assert_eq!(log.borrow().as_slice(), ["open=false"]);
    press(cx, "[");
    log.borrow_mut().clear();
    let from = bounds(cx, "zx-sidebar-rail").center();
    let near = from + point(px(3.), px(0.));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(near, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_up(near, MouseButton::Left, Modifiers::default());
    settle(cx);
    assert_eq!(log.borrow().as_slice(), ["open=false"]);
}

fn drag_start(cx: &mut VisualTestContext) -> gpui::Point<Pixels> {
    let from = bounds(cx, "zx-sidebar-rail").center();
    move_to(cx, f32::from(from.x), f32::from(from.y));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    advance(cx, 16);
    from
}

fn drag_by(cx: &mut VisualTestContext, from: gpui::Point<Pixels>, dx: f32) {
    cx.simulate_mouse_move(
        from + point(px(dx), px(0.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.run_until_parked();
    settle(cx);
}

fn drag_end(cx: &mut VisualTestContext, from: gpui::Point<Pixels>, dx: f32) {
    cx.simulate_mouse_up(
        from + point(px(dx), px(0.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    settle(cx);
}

#[gpui::test]
fn sidebar_drag_resizes_within_limits(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, basic);
    let from = drag_start(cx);
    drag_by(cx, from, 40.);
    assert_eq!(width(cx, "zx-sidebar"), 296.);
    drag_by(cx, from, 500.);
    assert_eq!(width(cx, "zx-sidebar"), 360.);
    drag_by(cx, from, -130.);
    assert_eq!(width(cx, "zx-sidebar"), 160.);
    drag_end(cx, from, -130.);
    assert_eq!(width(cx, "zx-sidebar"), 160.);
    assert!(log.borrow().is_empty(), "拖动不是点击,不切换开合");
}

#[gpui::test]
fn sidebar_drag_collapse_can_be_undone_before_release(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, basic);
    let from = drag_start(cx);
    drag_by(cx, from, -200.);
    assert_eq!(width(cx, "zx-sidebar"), 0.);
    drag_by(cx, from, -40.);
    assert_eq!(width(cx, "zx-sidebar"), 216.);
    drag_end(cx, from, -40.);
    assert_eq!(width(cx, "zx-sidebar"), 216.);
    assert_eq!(log.borrow().as_slice(), ["open=false", "open=true"]);
}

#[gpui::test]
fn sidebar_right_side_mirrors_key_and_drag(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        provider(&log)
            .sidebar(sidebar(&log).side(SidebarSide::Right))
            .into_any_element()
    });
    assert_eq!(f32::from(bounds(cx, "zx-sidebar").origin.x), 744.);
    press(cx, "[");
    assert!(log.borrow().is_empty());
    let from = drag_start(cx);
    drag_by(cx, from, -40.);
    drag_end(cx, from, -40.);
    assert_eq!(width(cx, "zx-sidebar"), 296.);
    press(cx, "]");
    assert_eq!(log.borrow().as_slice(), ["open=false"]);
}

fn peeking(log: Log, peek: SidebarPeek) -> AnyElement {
    provider(&log).peek(peek).default_open(false).into_any_element()
}

fn shown(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds("zx-sidebar-peek").is_some()
}

#[gpui::test]
fn sidebar_peek_hover_waits_and_leaves_by_geometry(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| peeking(log, SidebarPeek::Hover));
    move_to(cx, 4., 300.);
    advance(cx, 100);
    assert!(!shown(cx), "没停够 150ms");
    advance(cx, 80);
    settle(cx);
    assert!(shown(cx));
    let panel = bounds(cx, "zx-sidebar-peek");
    assert_eq!(f32::from(panel.origin.x), 0.);
    assert_eq!(f32::from(panel.origin.y), 8.);
    assert_eq!(f32::from(panel.size.width), 248.);
    // 离开后还没到 250ms 就回来:不收起。
    move_to(cx, 600., 300.);
    advance(cx, 200);
    move_to(cx, 100., 300.);
    advance(cx, 200);
    settle(cx);
    assert!(shown(cx));
    move_to(cx, 600., 300.);
    advance(cx, 300);
    settle(cx);
    assert!(!shown(cx));
    assert!(log.borrow().is_empty(), "peek 不固定侧栏");
}

#[gpui::test]
fn sidebar_peek_dismisses_and_pins(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| peeking(log, SidebarPeek::Click));
    let edge = point(px(4.), px(300.));
    let open_peek = |cx: &mut VisualTestContext| {
        cx.simulate_click(edge, Modifiers::default());
        settle(cx);
        assert!(shown(cx));
    };
    open_peek(cx);
    press(cx, "escape");
    assert!(!shown(cx));
    open_peek(cx);
    cx.simulate_click(point(px(700.), px(300.)), Modifiers::default());
    settle(cx);
    assert!(!shown(cx));
    assert!(log.borrow().is_empty());
    open_peek(cx);
    press(cx, "[");
    assert!(!shown(cx));
    assert_eq!(width(cx, "zx-sidebar"), 256.);
    assert_eq!(log.borrow().as_slice(), ["open=true"]);
}

#[gpui::test]
fn sidebar_drawer_takes_focus_and_returns_it(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        provider(&log).mobile_breakpoint(px(768.)).into_any_element()
    });
    cx.simulate_resize(size(px(600.), px(600.)));
    settle(cx);
    assert!(cx.debug_bounds("zx-sidebar-drawer").is_none());
    // 让触发按钮拿到键盘焦点再打开。
    tab(cx);
    press(cx, "enter");
    let drawer = bounds(cx, "zx-sidebar-drawer");
    assert_eq!(f32::from(drawer.origin.x), 0.);
    assert_eq!(f32::from(drawer.size.width), 288.);
    assert_eq!(f32::from(drawer.size.height), 600.);
    press(cx, "escape");
    assert!(cx.debug_bounds("zx-sidebar-drawer").is_none());
    // 焦点回到触发按钮:Enter 再次打开。
    press(cx, "enter");
    assert!(cx.debug_bounds("zx-sidebar-drawer").is_some());
    // 点 scrim 关闭;桌面状态不受影响。
    cx.simulate_click(point(px(500.), px(300.)), Modifiers::default());
    settle(cx);
    assert!(cx.debug_bounds("zx-sidebar-drawer").is_none());
    cx.simulate_resize(size(px(1000.), px(600.)));
    settle(cx);
    assert_eq!(width(cx, "zx-sidebar"), 256.);
    assert!(log.borrow().is_empty());
}

#[gpui::test]
fn sidebar_drawer_reopened_during_exit_takes_focus_again(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, |log, _, _| {
        provider(&log).mobile_breakpoint(px(768.)).into_any_element()
    });
    cx.simulate_resize(size(px(600.), px(600.)));
    settle(cx);
    tab(cx);
    press(cx, "enter");
    let keystroke = Keystroke::parse("escape").unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke,
        is_held: false,
        prefer_character_input: false,
    });
    advance(cx, 30);
    // 退场中按快捷键重新打开:抽屉拿回焦点,Escape 仍然关得掉。
    press(cx, "[");
    assert!(cx.debug_bounds("zx-sidebar-drawer").is_some());
    press(cx, "escape");
    assert!(cx.debug_bounds("zx-sidebar-drawer").is_none());
}

#[gpui::test]
fn sidebar_menu_is_one_tab_stop_and_arrows_skip_disabled(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        SidebarProvider::new("app")
            .mobile_breakpoint(px(0.))
            .h(px(600.))
            .sidebar(Sidebar::new().child(
                SidebarContent::new("content").child(SidebarGroup::new("g").child(menu(&log))),
            ))
            .into_any_element()
    });
    tab(cx);
    press(cx, "enter");
    press(cx, "down");
    press(cx, "enter");
    press(cx, "down");
    press(cx, "enter");
    press(cx, "up");
    press(cx, "enter");
    press(cx, "home");
    press(cx, "enter");
    press(cx, "end");
    press(cx, "enter");
    assert_eq!(
        log.borrow().as_slice(),
        ["home", "inbox", "home", "inbox", "home", "inbox"]
    );
}

#[gpui::test]
fn sidebar_action_does_not_press_the_row(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, basic);
    click(cx, "zx-sidebar-action-Options");
    click(cx, "zx-sidebar-row-Off");
    assert_eq!(log.borrow().as_slice(), ["options"]);
}

#[gpui::test]
fn sidebar_group_collapses_and_drops_rows_from_tab_order(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        SidebarProvider::new("app")
            .mobile_breakpoint(px(0.))
            .h(px(600.))
            .sidebar(Sidebar::new().child(SidebarContent::new("content").child(group(&log))))
            .into_any_element()
    });
    // 展开且静止时 chevron 槽不占位。
    assert_eq!(width(cx, "zx-sidebar-group-chevron"), 0.);
    click(cx, "zx-sidebar-group-label-Platform");
    assert_eq!(width(cx, "zx-sidebar-group-chevron"), 24.);
    assert!(cx.debug_bounds("zx-sidebar-row-Home").is_none());
    assert_eq!(log.borrow().as_slice(), ["group=false"]);
}

#[gpui::test]
fn sidebar_collapsed_group_rows_leave_the_tab_order(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        SidebarProvider::new("app")
            .mobile_breakpoint(px(0.))
            .h(px(600.))
            .sidebar(Sidebar::new().child(
                // 受控收起:Enter 落在标题上也展不开。
                SidebarContent::new("content").child(group(&log).open(false)),
            ))
            .into_any_element()
    });
    for _ in 0..4 {
        tab(cx);
        press(cx, "enter");
    }
    assert!(!log.borrow().iter().any(|entry| entry == "home"));
}

#[gpui::test]
fn sidebar_trailing_icons_share_one_axis(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, basic);
    let axis = |cx: &mut VisualTestContext, selector| f32::from(bounds(cx, selector).center().x);
    // G8:中心距内侧边 26px(侧栏右缘还有 1px 边线)。
    let group = axis(cx, "zx-sidebar-action-New");
    assert_eq!(axis(cx, "zx-sidebar-action-Options"), group);
    assert_eq!(axis(cx, "zx-sidebar-action-Find"), group);
    assert_eq!(group, 256. - 1. - 26.);
    let row = bounds(cx, "zx-sidebar-row-Inbox");
    let badge = bounds(cx, "zx-sidebar-badge-Inbox");
    assert_eq!(f32::from(row.right() - badge.right()), 8.);
}

#[gpui::test]
fn sidebar_rtl_mirrors_row_contents(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, basic);
    cx.update(|_, cx| LayoutDirection::Rtl.set_global(cx));
    cx.update(|window, _| window.refresh());
    settle(cx);
    let row = bounds(cx, "zx-sidebar-row-Inbox");
    let badge = bounds(cx, "zx-sidebar-badge-Inbox");
    assert_eq!(f32::from(badge.left() - row.left()), 8.);
    // `side` 是物理侧:侧栏还在左边,分区动作换到起始侧。
    assert_eq!(f32::from(bounds(cx, "zx-sidebar").origin.x), 0.);
    assert_eq!(
        f32::from(bounds(cx, "zx-sidebar-action-New").origin.x),
        14.
    );
}

#[gpui::test]
fn sidebar_sub_menu_hides_closed_rows(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, |log, window, cx| {
        let open = window.use_keyed_state("sub", cx, |_, _| false);
        let value = *open.read(cx);
        let toggle = open.clone();
        SidebarProvider::new("app")
            .mobile_breakpoint(px(0.))
            .h(px(600.))
            .sidebar(Sidebar::new().child(SidebarContent::new("content").child(
                SidebarGroup::new("g").child(
                    SidebarMenu::new("m").child(
                        SidebarMenuItem::new(
                            SidebarMenuButton::new("Docs").expanded(value).on_click(
                                move |_, cx| {
                                    toggle.update(cx, |open, cx| {
                                        *open = !*open;
                                        cx.notify();
                                    })
                                },
                            ),
                        )
                        .sub(SidebarMenuSub::new().open(value).child(
                            SidebarMenuSubItem::new(
                                SidebarMenuSubButton::new("Intro").on_click(note(&log, "intro")),
                            ),
                        )),
                    ),
                ),
            )))
            .into_any_element()
    });
    assert!(cx.debug_bounds("zx-sidebar-row-Docs/Intro").is_none());
    click(cx, "zx-sidebar-row-Docs");
    let parent = bounds(cx, "zx-sidebar-row-Docs");
    let child = bounds(cx, "zx-sidebar-row-Docs/Intro");
    // M13:左外边距 15 + 1px 线 + 内边距 8,子行高 28,右缘与父行对齐。
    assert_eq!(f32::from(child.origin.x - parent.origin.x), 24.);
    assert_eq!(child.right(), parent.right());
    assert_eq!(f32::from(child.size.height), 28.);
    assert_eq!(f32::from(parent.size.height), 32.);
    // 关到一半又打开:从当前高度反向。
    let at = parent.center();
    cx.simulate_click(at, Modifiers::default());
    advance(cx, 30);
    cx.simulate_click(at, Modifiers::default());
    settle(cx);
    assert_eq!(
        f32::from(bounds(cx, "zx-sidebar-row-Docs/Intro").size.height),
        28.
    );
}

#[gpui::test]
fn sidebar_input_reports_typing(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        let typed = log.clone();
        SidebarProvider::new("app")
            .mobile_breakpoint(px(0.))
            .h(px(600.))
            .sidebar(
                Sidebar::new().child(
                    SidebarHeader::new().child(
                        SidebarInput::new("search")
                            .default_value("ab")
                            .on_value_change(move |value, _, _| {
                                typed.borrow_mut().push(value.to_owned())
                            }),
                    ),
                ),
            )
            .into_any_element()
    });
    click(cx, "zx-sidebar-input");
    cx.simulate_keystrokes("end");
    cx.simulate_input("c");
    settle(cx);
    assert_eq!(log.borrow().last().map(String::as_str), Some("abc"));
}

#[gpui::test]
fn sidebar_callouts_show_two_behind_and_dismiss_after_exit(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, |log, _, _| {
        let dismissed = log.clone();
        SidebarProvider::new("app")
            .mobile_breakpoint(px(0.))
            .h(px(600.))
            .sidebar(
                Sidebar::new().child(
                    SidebarFooter::new().child(
                        SidebarCallouts::new("cards")
                            .child(SidebarCallout::new("a", "First", "one"))
                            .child(SidebarCallout::new("b", "Second", "two"))
                            .child(SidebarCallout::new("c", "Third", "three"))
                            .child(SidebarCallout::new("d", "Fourth", "four"))
                            .on_dismiss(move |value, _, _| {
                                let mut log = dismissed.borrow_mut();
                                if !log.iter().any(|entry| entry == value.as_ref()) {
                                    log.push(value.to_string());
                                }
                            }),
                    ),
                ),
            )
            .into_any_element()
    });
    let front = bounds(cx, "zx-sidebar-callout-a");
    let second = bounds(cx, "zx-sidebar-callout-b");
    let third = bounds(cx, "zx-sidebar-callout-c");
    assert!(cx.debug_bounds("zx-sidebar-callout-d").is_none(), "后面最多露两张");
    assert_eq!(f32::from(front.bottom() - second.bottom()), 12.);
    assert_eq!(f32::from(front.bottom() - third.bottom()), 24.);
    assert!(second.top() < front.top() && third.top() < second.top());
    // 悬停后整摞展开,后面的卡片不再和前一张重叠。
    let at = front.center();
    move_to(cx, f32::from(at.x), f32::from(at.y));
    settle(cx);
    let front = bounds(cx, "zx-sidebar-callout-a");
    let second = bounds(cx, "zx-sidebar-callout-b");
    let third = bounds(cx, "zx-sidebar-callout-c");
    assert!(second.bottom() <= front.top() && third.bottom() <= second.top());
    click(cx, "zx-sidebar-action-Dismiss First");
    assert_eq!(log.borrow().as_slice(), ["a"]);
}

#[gpui::test]
#[should_panic(expected = "SidebarProvider")]
fn sidebar_use_sidebar_outside_provider_panics(cx: &mut TestAppContext) {
    open(cx, |_, _, _| {
        let _ = use_sidebar();
        div().into_any_element()
    });
}
