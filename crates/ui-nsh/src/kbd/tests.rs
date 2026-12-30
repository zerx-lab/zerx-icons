use std::time::{Duration, SystemTime};

use nsh_core::element::input;
use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::button::button;

const SETTLE: Duration = Duration::from_millis(100);

#[component]
fn ListenApp() -> impl IntoElement {
    let log = signal(String::new());
    let enabled = signal(true);
    let note = move |entry: &'static str| move || log.update(|log| log.push_str(entry));
    view()
        .items_start()
        .child(
            keyboard_shortcut()
                .shortcut(Some("mod+k".into()))
                .on_shortcut(note("palette;")),
        )
        .child(
            keyboard_shortcut()
                .shortcut(Some("/".into()))
                .on_shortcut(note("search;")),
        )
        .child(
            keyboard_shortcut()
                .shortcut(Some("?".into()))
                .on_shortcut(note("help;")),
        )
        .child(
            keyboard_shortcut()
                .shortcut(Some("e".into()))
                .enabled(move || enabled.get())
                .on_shortcut(note("edit;")),
        )
        .child(
            keyboard_shortcut()
                .shortcut(Some("j".into()))
                .on_shortcut(note("scoped;"))
                .child(button().child("Inside")),
        )
        .child(input().test_id("field"))
        .child(button().on_click(move || enabled.set(false)).child("Mute"))
        .child(text(move || log.get()).test_id("log"))
}

fn start() -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::MacOs,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<ListenApp>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn log(app: &Headless) -> String {
    // 空文本匹配不到任何内容
    app.screen().match_texts("id:log").unwrap().pop().unwrap_or_default()
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

#[test]
fn mod_accepts_command_and_control_and_extra_modifiers_do_not_match() {
    let mut app = start();
    key(&mut app, "cmd+k");
    key(&mut app, "ctrl+k");
    key(&mut app, "k");
    key(&mut app, "cmd+shift+k");
    assert_eq!(log(&app), "palette;palette;");
}

#[test]
fn symbols_typed_with_shift_are_distinct_from_their_base_key() {
    let mut app = start();
    key(&mut app, "/");
    key(&mut app, "shift+/");
    assert_eq!(log(&app), "search;help;");
}

#[test]
fn bare_keys_stay_in_text_fields_but_modified_ones_still_fire() {
    let mut app = start();
    // Inside,然后是输入框
    key(&mut app, "tab");
    key(&mut app, "tab");
    key(&mut app, "/");
    key(&mut app, "e");
    assert_eq!(log(&app), "");
    key(&mut app, "cmd+k");
    assert_eq!(log(&app), "palette;");
}

#[test]
fn disabled_and_scoped_shortcuts_only_fire_when_allowed() {
    let mut app = start();
    key(&mut app, "e");
    key(&mut app, "j");
    assert_eq!(log(&app), "edit;");

    key(&mut app, "tab");
    key(&mut app, "j");
    assert_eq!(log(&app), "edit;scoped;");

    app.press("Mute").unwrap();
    app.fast_forward(SETTLE).unwrap();
    key(&mut app, "e");
    assert_eq!(log(&app), "edit;scoped;");
}

#[test]
fn caps_follow_the_platform() {
    let keys = Keys::from("mod+shift+p");
    assert_eq!(group_caps(&keys, true), ["⌘", "⇧", "P"]);
    assert_eq!(group_caps(&keys, false), ["Ctrl", "Shift", "P"]);
    // 已经画好的写法和末尾的加号
    assert_eq!(group_caps(&Keys::from("⌘K"), false), ["⌘", "K"]);
    assert_eq!(group_caps(&Keys::from("mod++"), false), ["Ctrl", "+"]);
    assert_eq!(split_keys(&Keys::from("Ctrl+K")), ["Ctrl", "K"]);
    assert_eq!(split_keys(&Keys::from("⌘↵")), ["⌘", "↵"]);
}
