use std::rc::Rc;
use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;

const SETTLE: Duration = Duration::from_millis(300);

fn note(log: Signal<String>, entry: &'static str) -> impl Fn() + 'static {
    move || log.update(|log| log.push_str(entry))
}

#[component]
fn PressApp() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(button().on_click(note(log, "save;")).child("Save"))
        .child(
            button()
                .disabled(true)
                .on_click(note(log, "off;"))
                .child("Off"),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn LoadingApp() -> impl IntoElement {
    let log = signal(String::new());
    let loading = signal(false);
    view()
        .items_start()
        .child(
            button()
                .label("Send")
                .loading(move || loading.get())
                .on_click(move || {
                    log.update(|log| log.push_str("send;"));
                    loading.set(true);
                })
                .child("Send"),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct TriggerProps {
    #[prop(default)]
    pub children: Prop<Children>,
}

/// 外层触发器的替身:要锚点(按钮换成视图根元素),记录按下。
#[component]
fn Trigger(props: TriggerProps) -> impl IntoElement {
    let log = use_context::<Signal<String>>().expect("log");
    let mut slot = ButtonSlot::inherit();
    slot.anchor();
    slot.on_press.push(Rc::new(note(log, "open;")));
    slot.provide();
    view().child(props.children)
}

#[component]
fn SlotApp() -> impl IntoElement {
    let log = signal(String::new());
    provide_context(log);
    view()
        .items_start()
        .child(trigger().child(button().on_click(note(log, "click;")).child("Menu")))
        .child(
            trigger().child(
                button()
                    .disabled(true)
                    .on_click(note(log, "off;"))
                    .child("Locked"),
            ),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn NamedApp() -> impl IntoElement {
    view()
        .items_start()
        .child(
            button()
                .size(Some(ButtonSize::Icon))
                .label("Archive")
                .child("A"),
        )
        .child(button().shortcut("⌘↵").child("Submit"))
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
    app.screen().match_texts("id:log").unwrap().remove(0)
}

fn key(app: &mut Headless, key: &str) {
    app.press_key(key).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

fn press(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.fast_forward(SETTLE).unwrap();
}

#[test]
fn pointer_enter_and_space_activate() {
    let mut app = start::<PressApp>();
    press(&mut app, "Save");
    assert_eq!(log(&app), "save;");

    key(&mut app, "tab");
    key(&mut app, "enter");
    key(&mut app, "space");
    assert_eq!(log(&app), "save;save;save;");
}

#[test]
fn disabled_button_does_not_activate() {
    let mut app = start::<PressApp>();
    let _ = app.press("Off");
    // 焦点跳过禁用的按钮,一直回到 Save
    key(&mut app, "tab");
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "save;");
}

#[test]
fn loading_button_is_busy_and_does_not_activate_again() {
    let mut app = start::<LoadingApp>();
    key(&mut app, "tab");
    key(&mut app, "enter");
    assert_eq!(log(&app), "send;");
    assert!(app.screen().accessibility_state("label:Send").unwrap().busy);

    key(&mut app, "enter");
    key(&mut app, "space");
    let _ = app.press("label:Send");
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(log(&app), "send;");
}

#[test]
fn wrapper_behavior_reaches_the_button_by_pointer_and_keyboard() {
    let mut app = start::<SlotApp>();
    press(&mut app, "Menu");
    assert_eq!(log(&app), "open;click;");

    key(&mut app, "tab");
    key(&mut app, "enter");
    key(&mut app, "space");
    assert_eq!(log(&app), "open;click;open;click;open;click;");

    let _ = app.press("Locked");
    app.fast_forward(SETTLE).unwrap();
    assert_eq!(log(&app), "open;click;open;click;open;click;");
}

#[test]
fn icon_button_is_named_and_shortcut_caps_are_shown() {
    let app = start::<NamedApp>();
    assert_eq!(app.screen().count("label:Archive").unwrap(), 1);
    assert!(app.screen().shows("⌘"));
    assert!(app.screen().shows("↵"));
}
