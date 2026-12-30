//! Banner 与 Confirmation 的行为:关闭、受控显隐、操作按钮、回答与键盘。

use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::banner::{
    ConfirmationState, banner, banner_action, banner_actions, banner_title, confirmation,
};
use zerx_ui_nsh::glyphs::icon;

const SETTLE: Duration = Duration::from_millis(1000);

fn note(log: Signal<String>, entry: &'static str) -> impl Fn() + Copy + 'static {
    move || log.update(|log| log.push_str(entry))
}

fn open_change(log: Signal<String>) -> impl Fn(&bool) + 'static {
    move |open: &bool| log.update(|log| log.push_str(&format!("open={open};")))
}

#[component]
fn DismissApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .child(
            banner()
                .dismissible(true)
                .on_dismiss(note(log, "dismiss;"))
                .on_open_change(open_change(log))
                .child(banner_title().child("Saved"))
                .child(
                    banner_actions()
                        .child(banner_action().on_click(note(log, "undo;")).child("Undo"))
                        .child(
                            banner_action()
                                .disabled(true)
                                .on_click(note(log, "share;"))
                                .child("Share"),
                        ),
                ),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn ControlledApp() -> impl IntoElement {
    let log = signal(String::new());
    let open = signal(true);
    view()
        .child(
            banner()
                .dismissible(true)
                .dismiss_label("Close banner")
                .open(move || Some(open.get()))
                .on_open_change(open_change(log))
                .child(banner_title().child("Saved")),
        )
        .child(text("hide").on_press(move || open.set(false)))
        .child(text("show").on_press(move || open.set(true)))
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn ConfirmApp() -> impl IntoElement {
    let log = signal(String::new());
    let state = signal(ConfirmationState::Requested);
    view()
        .child(
            confirmation()
                .title("Run build?")
                .state(move || state.get())
                .on_approve(move || {
                    note(log, "approve;")();
                    state.set(ConfirmationState::Approved);
                })
                .on_deny(move || {
                    note(log, "deny;")();
                    state.set(ConfirmationState::Denied);
                }),
        )
        .child(text("ask again").on_press(move || state.set(ConfirmationState::Requested)))
        .child(text(move || log.get()).test_id("log"))
}

fn start<C: Component<Props: Default>>() -> Headless {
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
        .into_iter()
        .next()
        .unwrap_or_default()
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.run_for(SETTLE).unwrap();
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.run_for(SETTLE).unwrap();
}

fn marked(id: &'static str) -> impl IntoElement {
    view().test_id(id).child(icon().d("M6 16h12"))
}

#[component]
fn CustomIconApp() -> impl IntoElement {
    // 测试窗口宽 390,超出的部分选择器找不到
    view()
        .w(px(360.0))
        .child(
            banner()
                .icon(marked("banner-icon"))
                .child(banner_title().child("Saved"))
                .child(banner_actions().child(marked("action-icon"))),
        )
        .child(
            confirmation()
                .title("Run build?")
                .icon(marked("confirmation-icon")),
        )
}

#[test]
fn custom_icon_takes_the_banner_icon_size_and_actions_keep_theirs() {
    let app = start::<CustomIconApp>();
    let size = |id: &str| {
        let layout = app.screen().layout(id).unwrap();
        let size = layout.unwrap_or_else(|| panic!("{id} is not on screen")).bounds.size;
        (size.width.0, size.height.0)
    };
    assert_eq!(size("id:banner-icon"), (20.0, 20.0));
    assert_eq!(size("id:confirmation-icon"), (20.0, 20.0));
    assert_eq!(size("id:action-icon"), (16.0, 16.0));
}

#[test]
fn dismiss_removes_the_banner_and_reports() {
    let mut app = start::<DismissApp>();
    press(&mut app, "label:Dismiss");
    assert_eq!(log(&app), "dismiss;open=false;");
    assert!(!app.shows("Saved"));
}

#[test]
fn actions_report_and_disabled_one_does_not() {
    let mut app = start::<DismissApp>();
    press(&mut app, "Undo");
    assert!(app.press("Share").is_err());
    assert_eq!(log(&app), "undo;");
}

#[test]
fn keyboard_reaches_actions_before_the_close_button() {
    let mut app = start::<DismissApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "undo;");
    // 禁用的 Share 被跳过
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "undo;dismiss;open=false;");
}

#[test]
fn controlled_banner_waits_for_the_owner() {
    let mut app = start::<ControlledApp>();
    press(&mut app, "label:Close banner");
    assert_eq!(log(&app), "open=false;");
    assert!(app.shows("Saved"));
    press(&mut app, "hide");
    assert!(!app.shows("Saved"));
    press(&mut app, "show");
    assert!(app.shows("Saved"));
}

#[test]
fn confirmation_answer_replaces_the_buttons() {
    let mut app = start::<ConfirmApp>();
    press(&mut app, "Approve");
    assert_eq!(log(&app), "approve;");
    assert!(!app.shows("Approve"));
    assert!(!app.shows("Deny"));
    assert!(app.shows("Approved"));
    press(&mut app, "ask again");
    press(&mut app, "Deny");
    assert_eq!(log(&app), "approve;deny;");
    assert!(app.shows("Denied"));
    assert!(!app.shows("Approve"));
}

#[test]
fn confirmation_keyboard_reaches_approve_first() {
    let mut app = start::<ConfirmApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "approve;");
}
