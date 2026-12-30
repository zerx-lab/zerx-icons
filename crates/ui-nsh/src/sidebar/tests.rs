use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{DragOptions, Headless, windowed_root};

use super::*;
use crate::dropdown::{dropdown_content, dropdown_menu, dropdown_trigger};
use crate::menu::menu_item;
use crate::theme::zx_theme;

const SETTLE: Duration = Duration::from_millis(900);

type Log = Signal<String>;

fn record(log: Log, entry: impl std::fmt::Display) {
    log.update(|log| log.push_str(&format!("{entry};")));
}

fn row(log: Log, name: &'static str) -> impl IntoElement {
    sidebar_menu_item().child(
        sidebar_menu_button()
            .on_click(move || record(log, name))
            .child(name),
    )
}

fn rows(log: Log) -> impl IntoElement {
    sidebar_content()
        .child(
            sidebar_group()
                .child(sidebar_group_label().child("Platform"))
                .child(
                    sidebar_menu()
                        .child(row(log, "Home"))
                        .child(row(log, "Inbox"))
                        .child(
                            sidebar_menu_item()
                                .child(sidebar_menu_button().child("Docs"))
                                .child(
                                    sidebar_menu_sub().open(false).child(
                                        sidebar_menu_sub_item().child(
                                            sidebar_menu_sub_button().child("Install"),
                                        ),
                                    ),
                                ),
                        ),
                ),
        )
        .child(
            sidebar_group()
                .collapsible(true)
                .child(sidebar_group_label().child("Projects"))
                .child(sidebar_menu().child(row(log, "Website"))),
        )
}

fn inset(log: Log) -> impl IntoElement {
    sidebar_inset()
        .child(sidebar_trigger())
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn BasicApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .peek(SidebarPeek::Click)
        .on_open_change(move |open: &bool| record(log, open))
        .child(sidebar().child(rows(log)))
        .child(inset(log))
}

#[component]
fn ControlledApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .open(Some(true))
        .on_open_change(move |open: &bool| record(log, open))
        .child(sidebar().child(rows(log)))
        .child(inset(log))
}

#[component]
fn MobileApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(10_000.0)
        .child(sidebar().child(rows(log)))
        .child(inset(log))
}

#[component]
fn CalloutApp() -> impl IntoElement {
    let log = signal(String::new());
    let items = signal(vec!["trial", "invite"]);
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .child(
            sidebar().child(
                sidebar_footer().child(
                    sidebar_callouts()
                        .on_dismiss(move |value: &SharedString| {
                            record(log, value);
                            items.update(|items| items.retain(|item| *item != value.as_ref()));
                        })
                        .child(dynamic(move || {
                            items
                                .get()
                                .into_iter()
                                .map(|item| {
                                    sidebar_callout()
                                        .value(SharedString::from(item))
                                        .label(SharedString::from(format!("Dismiss {item}")))
                                        .child(view().h(px(60.0)).child(text(item)))
                                        .into_element()
                                })
                                .collect::<Vec<_>>()
                        })),
                ),
            ),
        )
        .child(inset(log))
}

/// 两层 Provider:外层在左,内层放在外层的主区里。
#[component]
fn NestedApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .on_open_change(move |open: &bool| record(log, format!("outer {open}")))
        .child(sidebar().child(sidebar_content()))
        .child(
            sidebar_inset().child(
                sidebar_provider()
                    .mobile_breakpoint(0.0)
                    .on_open_change(move |open: &bool| record(log, format!("inner {open}")))
                    .child(
                        sidebar().child(
                            sidebar_content().child(
                                sidebar_group().child(sidebar_menu().child(row(log, "Nested"))),
                            ),
                        ),
                    )
                    .child(sidebar_inset().child(text(move || log.get()).test_id("log"))),
            ),
        )
}

#[component]
fn FieldApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .on_open_change(move |open: &bool| record(log, open))
        .child(
            sidebar().child(
                sidebar_header().child(
                    sidebar_input()
                        .label("Search")
                        .on_value_change(move |value: &SharedString| record(log, value)),
                ),
            ),
        )
        .child(inset(log))
}

#[component]
fn RightApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .child(sidebar().side(SidebarSide::Right).child(rows(log)))
        .child(inset(log))
}

#[component]
fn ControlledGroupApp() -> impl IntoElement {
    let log = signal(String::new());
    let open = signal(false);
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .child(
            sidebar().child(
                sidebar_content().child(
                    sidebar_group()
                        .collapsible(true)
                        .open(Some(false))
                        .on_open_change(move |next: &bool| record(log, next))
                        .child(sidebar_group_label().child("Fixed"))
                        .child(sidebar_menu().child(row(log, "Pinned"))),
                ),
            ),
        )
        .child(
            sidebar_inset()
                .child(
                    view()
                        .test_id("outside")
                        .w(px(10.0))
                        .h(px(10.0))
                        .on_press(move |_: &PressEvent| open.set(true)),
                )
                .child(
                    sidebar_group()
                        .collapsible(true)
                        .open(Some(false))
                        .child(sidebar_group_label().child("Outer"))
                        .child(sidebar_menu().child(row(log, "Followed"))),
                )
                .child(text(move || log.get()).test_id("log")),
        )
}

/// 行尾动作带下拉菜单,浮出模式下用。
#[component]
fn MenuApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .peek(SidebarPeek::Hover)
        .default_open(false)
        .child(
            sidebar().child(
                sidebar_content().child(
                    sidebar_group().child(
                        sidebar_menu().child(
                            sidebar_menu_item()
                                .child(
                                    sidebar_menu_button()
                                        .on_click(move || record(log, "row"))
                                        .child("Website"),
                                )
                                .child(
                                    dropdown_menu()
                                        .child(dropdown_trigger().child(
                                            sidebar_menu_action().label("Options").child("…"),
                                        ))
                                        .child(dropdown_content().child(
                                            menu_item()
                                                .label("Rename")
                                                .on_select(move || record(log, "rename")),
                                        )),
                                ),
                        ),
                    ),
                ),
            ),
        )
        .child(inset(log))
}

#[component]
fn ReducedApp() -> impl IntoElement {
    zx_theme().reduced_motion(Some(true)).child(callout_app())
}

#[component]
fn SnapshotApp() -> impl IntoElement {
    let log = signal(String::new());
    sidebar_provider()
        .mobile_breakpoint(0.0)
        .on_state_change(move |snapshot: &SidebarSnapshot| {
            record(log, format!("{} {}", snapshot.state, snapshot.width));
        })
        .child(sidebar().child(rows(log)))
        .child(inset(log))
}

fn start<C: nsh_core::element::Component>() -> Headless
where
    C::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<C>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn drag_rail(app: &mut Headless, by: f32) {
    app.drag(
        "id:zx-sidebar-rail",
        point(px(by), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
}

/// 主区左缘,也就是侧栏列占掉的宽度。
fn inset_x(app: &Headless) -> f32 {
    app.screen()
        .layout("id:zx-sidebar-inset")
        .unwrap()
        .unwrap()
        .bounds
        .origin
        .x
        .0
}

#[test]
fn trigger_and_shortcut_reflow_the_inset_and_report() {
    let mut app = start::<BasicApp>();
    assert_eq!(inset_x(&app), 256.0);
    press(&mut app, "Toggle Sidebar");
    assert_eq!(inset_x(&app), 0.0);
    key(&mut app, "[");
    assert_eq!(inset_x(&app), 256.0);
    assert_eq!(log(&app), "false;true;");
}

#[test]
fn controlled_open_only_reports() {
    let mut app = start::<ControlledApp>();
    press(&mut app, "Toggle Sidebar");
    assert_eq!(inset_x(&app), 256.0);
    assert_eq!(log(&app), "false;");
}

#[test]
fn rail_drag_resizes_within_limits_collapses_and_click_toggles() {
    let mut app = start::<BasicApp>();
    drag_rail(&mut app, 60.0);
    assert_eq!(inset_x(&app), 316.0);
    drag_rail(&mut app, 200.0);
    assert_eq!(inset_x(&app), 360.0);
    drag_rail(&mut app, -340.0);
    assert_eq!(inset_x(&app), 0.0);
    assert_eq!(log(&app), "false;");
}

#[test]
fn a_collapsed_group_and_a_closed_sub_menu_hide_their_rows() {
    let mut app = start::<BasicApp>();
    assert!(app.screen().shows("Website"));
    assert!(app.press("Install").is_err());
    press(&mut app, "Projects");
    assert!(app.press("Website").is_err());
    press(&mut app, "Projects");
    press(&mut app, "Website");
    assert_eq!(log(&app), "Website;");
}

#[test]
fn a_menu_is_one_tab_stop_with_arrows_that_wrap() {
    let mut app = start::<BasicApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    key(&mut app, "down");
    key(&mut app, "enter");
    // 收起的子行不参与:从首行向上绕到末行 Docs,再向上是 Inbox
    key(&mut app, "home");
    key(&mut app, "up");
    key(&mut app, "up");
    key(&mut app, "enter");
    assert_eq!(log(&app), "Home;Inbox;Inbox;");
}

#[test]
fn a_peeking_sidebar_floats_without_moving_the_content() {
    let mut app = start::<BasicApp>();
    press(&mut app, "Toggle Sidebar");
    assert!(app.press("Home").is_err());
    press(&mut app, "Peek sidebar");
    assert_eq!(inset_x(&app), 0.0);
    press(&mut app, "Home");
    key(&mut app, "escape");
    assert!(app.press("Home").is_err());
    assert_eq!(log(&app), "false;Home;");
}

#[test]
fn a_narrow_window_uses_a_modal_drawer_closed_by_its_scrim() {
    let mut app = start::<MobileApp>();
    assert_eq!(inset_x(&app), 0.0);
    assert!(!app.screen().shows("Website"));
    press(&mut app, "Toggle Sidebar");
    assert!(app.screen().shows("Website"));
    app.press_at("id:zx-sidebar-scrim", point(px(600.0), px(100.0)))
        .unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(!app.screen().shows("Website"));
}

#[test]
fn the_shortcut_is_left_to_a_focused_field() {
    let mut app = start::<FieldApp>();
    press(&mut app, "Search");
    key(&mut app, "[");
    assert_eq!(inset_x(&app), 256.0);
    assert_eq!(log(&app), "[;");
}

#[test]
fn only_one_of_several_providers_answers_the_shortcut() {
    let mut app = start::<NestedApp>();
    key(&mut app, "[");
    assert_eq!(log(&app), "outer false;");
    key(&mut app, "[");
    // 焦点进到内层后,轮到内层响应
    key(&mut app, "tab");
    key(&mut app, "[");
    assert_eq!(log(&app), "outer false;outer true;inner false;");
}

#[test]
fn a_right_sidebar_mirrors_the_column_the_rail_and_the_shortcut() {
    let mut app = start::<RightApp>();
    let width = |app: &Headless| {
        app.screen()
            .layout("id:zx-sidebar-inset")
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width
            .0
    };
    let full = width(&app) + 256.0;
    assert_eq!(inset_x(&app), 0.0);
    drag_rail(&mut app, -60.0);
    assert_eq!(width(&app), full - 316.0);
    key(&mut app, "[");
    assert_eq!(width(&app), full - 316.0);
    key(&mut app, "]");
    assert_eq!(width(&app), full);
}

#[test]
fn a_controlled_group_only_reports_its_toggle() {
    let mut app = start::<ControlledGroupApp>();
    assert!(app.press("Pinned").is_err());
    press(&mut app, "Fixed");
    assert!(app.press("Pinned").is_err());
    assert_eq!(log(&app), "true;");
}

#[test]
fn an_open_menu_keeps_the_peeking_sidebar_and_does_not_press_the_row() {
    let mut app = start::<MenuApp>();
    press(&mut app, "Peek sidebar");
    press(&mut app, "Options");
    app.hover("id:log").unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(app.screen().shows("Website"));
    press(&mut app, "Rename");
    assert_eq!(log(&app), "rename;");
}

#[test]
fn reduced_motion_still_finishes_a_dismissal() {
    // 位移动画被跳过时,离场仍要走到头并回报
    let mut app = start::<ReducedApp>();
    press(&mut app, "Dismiss trial");
    assert_eq!(log(&app), "trial;");
    assert!(!app.screen().shows("trial"));
}

#[test]
fn state_changes_are_reported_from_the_first_frame() {
    let mut app = start::<SnapshotApp>();
    assert_eq!(log(&app), "expanded 256;");
    press(&mut app, "Toggle Sidebar");
    assert_eq!(log(&app), "expanded 256;collapsed 256;");
}

#[test]
fn a_dismissed_callout_reports_once_and_promotes_the_next() {
    let mut app = start::<CalloutApp>();
    press(&mut app, "Dismiss trial");
    assert_eq!(log(&app), "trial;");
    assert!(app.screen().shows("invite"));
    assert!(!app.screen().shows("trial"));
}
