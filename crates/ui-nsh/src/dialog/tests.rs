use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

/// 进退场弹簧与退场曲线都走完。
const SETTLE: Duration = Duration::from_millis(600);

fn confirm(label: &'static str, log: Signal<String>) -> impl IntoElement {
    button()
        .on_click(move || log.update(|log| log.push_str(&format!("{label};"))))
        .child(label)
}

#[component]
fn DialogApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            dialog()
                .on_open_change(move |open: &bool| {
                    log.update(|log| log.push_str(if *open { "open;" } else { "close;" }))
                })
                .child(
                    dialog_trigger()
                        .as_child(true)
                        .child(button().child("New project")),
                )
                .child(
                    dialog_content()
                        .child(dialog_title().child("Create project"))
                        .child(
                            dialog_footer()
                                .child(confirm("First", log))
                                .child(confirm("Second", log)),
                        )
                        .child(
                            dialog()
                                .child(
                                    dialog_trigger()
                                        .as_child(true)
                                        .child(button().child("More")),
                                )
                                .child(
                                    dialog_content()
                                        .child(dialog_title().child("Inner panel"))
                                        .child(confirm("Third", log)),
                                ),
                        ),
                ),
        )
        .child(confirm("Outside", log))
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn NonModalApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            dialog()
                .modal(false)
                .child(
                    dialog_trigger()
                        .as_child(true)
                        .child(button().child("Open")),
                )
                .child(
                    dialog_content()
                        .child(dialog_title().child("Side note"))
                        .child(confirm("Inside", log)),
                ),
        )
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

/// 空记录不会画出文字,按空串算。
fn log(app: &Headless) -> String {
    let mut texts = app.screen().match_texts("id:log").unwrap();
    texts.pop().unwrap_or_default()
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn shows(app: &Headless, text: &str) -> bool {
    app.screen().shows(text)
}

#[test]
fn opens_from_its_trigger_and_closes_from_its_parts() {
    let mut app = start::<DialogApp>();
    assert!(!shows(&app, "Create project"));

    press(&mut app, "New project");
    assert!(shows(&app, "Create project"));
    press(&mut app, "label:Close");
    assert!(!shows(&app, "Create project"));

    press(&mut app, "New project");
    // 遮罩的中心被面板盖着,按在左上角
    app.press_at("id:zx-dialog-backdrop", point(px(4.0), px(4.0)))
        .unwrap();
    app.fast_forward(SETTLE).unwrap();
    assert!(!shows(&app, "Create project"));
    assert_eq!(log(&app), "open;close;open;close;");
}

#[test]
fn keyboard_focus_stays_inside_and_returns_to_the_trigger() {
    let mut app = start::<DialogApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert!(shows(&app, "Create project"));

    // 打开时落在第一个按钮上
    key(&mut app, "enter");
    assert_eq!(log(&app), "open;First;");
    // First、Second、More、关闭按钮,然后回到 First;背景里的 Outside 走不到
    for _ in 0..4 {
        key(&mut app, "tab");
    }
    key(&mut app, "enter");
    assert_eq!(log(&app), "open;First;First;");

    key(&mut app, "escape");
    assert!(!shows(&app, "Create project"));
    key(&mut app, "enter");
    assert!(shows(&app, "Create project"), "焦点应回到触发按钮");
}

#[test]
fn escape_returns_focus_to_a_trigger_opened_by_pointer() {
    let mut app = start::<DialogApp>();
    press(&mut app, "New project");
    key(&mut app, "escape");
    assert!(!shows(&app, "Create project"));
    key(&mut app, "enter");
    assert!(shows(&app, "Create project"), "焦点应回到触发按钮");
}

#[test]
fn escape_closes_only_the_top_dialog() {
    let mut app = start::<DialogApp>();
    press(&mut app, "New project");
    press(&mut app, "More");
    assert!(shows(&app, "Inner panel"));

    key(&mut app, "escape");
    assert!(!shows(&app, "Inner panel"));
    assert!(shows(&app, "Create project"));

    key(&mut app, "escape");
    assert!(!shows(&app, "Create project"));
}

#[test]
fn reopening_while_it_leaves_keeps_it_open() {
    let mut app = start::<DialogApp>();
    press(&mut app, "New project");
    app.press_key("escape").unwrap();
    app.fast_forward(Duration::from_millis(30)).unwrap();
    press(&mut app, "New project");
    assert!(shows(&app, "Create project"));
}

#[test]
fn non_modal_takes_focus_and_closes_on_escape() {
    let mut app = start::<NonModalApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert!(shows(&app, "Side note"));
    key(&mut app, "enter");
    assert_eq!(log(&app), "Inside;");

    key(&mut app, "escape");
    assert!(!shows(&app, "Side note"));
    key(&mut app, "enter");
    assert!(shows(&app, "Side note"), "焦点应回到触发按钮");
}
