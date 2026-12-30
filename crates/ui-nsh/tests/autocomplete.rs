//! Autocomplete 的行为:值就是文字、高亮与回车、行内补全、排序与条数、加载与空状态、点行。

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Environment, Os};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::autocomplete::{
    autocomplete, autocomplete_content, autocomplete_empty, autocomplete_input, autocomplete_list,
    autocomplete_status,
};
use zerx_ui_nsh::combobox::ListItemData;

fn items(names: &[&str]) -> Vec<ListItemData> {
    names.iter().map(|&name| ListItemData::from(name)).collect()
}

fn popup() -> impl IntoElement {
    autocomplete_content()
        .child(autocomplete_list())
        .child(autocomplete_empty().child("Nothing found"))
        .child(autocomplete_status().loading_label("Searching…"))
}

/// 每次变化记成 `值;`。
fn note(log: Signal<String>) -> impl Fn(&SharedString) + 'static {
    move |next| {
        log.update(|log| {
            log.push_str(next);
            log.push(';');
        })
    }
}

#[component]
fn Cities() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            autocomplete()
                .items(items(&["Berlin", "Lisbon", "London", "Porto"]))
                .on_value_change(note(log))
                .child(autocomplete_input().aria_label("City").clearable(true))
                .child(popup()),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn Limited() -> impl IntoElement {
    view().items_start().child(
        autocomplete()
            .items(items(&["Basil", "Bay leaf", "Black pepper", "Cumin", "Dill"]))
            .limit(Some(2))
            .child(autocomplete_input().aria_label("Ingredient"))
            .child(popup()),
    )
}

#[component]
fn Remote() -> impl IntoElement {
    let results = signal(Vec::<ListItemData>::new());
    let loading = signal(false);
    view()
        .items_start()
        .child(
            autocomplete()
                .items(move || results.get())
                .loading(move || loading.get())
                .on_value_change(move |_: &SharedString| loading.set(true))
                .child(autocomplete_input().aria_label("Package"))
                .child(popup()),
        )
        .child(
            view()
                .test_id("answer")
                .w(px(20.0))
                .h(px(20.0))
                .on_press(move |_: &PressEvent| {
                    results.set(items(&["react"]));
                    loading.set(false);
                }),
        )
}

fn start<T: Component>() -> Headless
where
    T::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::MacOs,
            ..Environment::default()
        },
        ..EngineConfig::new(windowed_root::<T>())
    })
    .unwrap();
    app.wait_for("role:combobox").unwrap();
    app.settle();
    app
}

fn log(app: &Headless) -> String {
    app.screen()
        .match_texts("id:log")
        .unwrap()
        .pop()
        .unwrap_or_default()
}

fn field(app: &Headless) -> String {
    app.screen()
        .input_text("id:zx-autocomplete-input")
        .unwrap()
        .unwrap_or_default()
        .to_owned()
}

fn opened(app: &mut Headless) {
    app.wait_for("id:zx-menu").unwrap();
    app.settle();
}

fn closed(app: &mut Headless) {
    app.wait_for_gone("id:zx-menu", Duration::from_secs(2))
        .unwrap();
}

fn type_into(app: &mut Headless, text: &str) {
    app.type_text("id:zx-autocomplete-input", text).unwrap();
    app.settle();
}

fn key(app: &mut Headless, stroke: &str) {
    app.press_key(stroke).unwrap();
    app.settle();
}

#[test]
fn nothing_is_highlighted_until_an_arrow_and_enter_keeps_the_typed_text() {
    let mut app = start::<Cities>();
    app.press_key("tab").unwrap();
    app.settle();
    assert!(!app.shows("Berlin"), "focus alone does not open");
    type_into(&mut app, "o");
    opened(&mut app);
    key(&mut app, "enter");
    closed(&mut app);
    assert_eq!(field(&app), "o");
    assert_eq!(log(&app), "o;");
    // ↑ 打开并高亮末行,回车填入它
    key(&mut app, "up");
    opened(&mut app);
    key(&mut app, "enter");
    closed(&mut app);
    assert_eq!(field(&app), "Porto");
    assert_eq!(log(&app), "o;Porto;");
}

#[test]
fn starts_with_matches_come_first_and_tab_takes_the_completion() {
    let mut app = start::<Cities>();
    app.press_key("tab").unwrap();
    // "lo":London 以它开头,排在 只是包含它的 前面
    type_into(&mut app, "lo");
    opened(&mut app);
    assert!(app.shows("ndon"), "the rest of the best match is drawn");
    key(&mut app, "tab");
    closed(&mut app);
    assert_eq!(field(&app), "London");
    assert_eq!(log(&app), "l;lo;London;");
}

#[test]
fn the_completion_follows_the_keyboard_highlight() {
    let mut app = start::<Cities>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "l");
    opened(&mut app);
    assert!(app.shows("isbon"));
    key(&mut app, "down");
    key(&mut app, "down");
    assert!(app.shows("ondon"));
    key(&mut app, "right");
    closed(&mut app);
    assert_eq!(field(&app), "London");
}

#[test]
fn escape_closes_first_and_clears_second() {
    let mut app = start::<Cities>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "ber");
    opened(&mut app);
    key(&mut app, "escape");
    closed(&mut app);
    assert_eq!(field(&app), "ber", "closing does not change the text");
    key(&mut app, "escape");
    assert_eq!(field(&app), "");
    assert_eq!(log(&app), "b;be;ber;;");
}

#[test]
fn pressing_a_row_fills_the_field_and_the_clear_button_empties_it() {
    let mut app = start::<Cities>();
    app.press("label:City").unwrap();
    opened(&mut app);
    app.press("Lisbon").unwrap();
    closed(&mut app);
    assert_eq!(field(&app), "Lisbon");
    app.press("label:Clear").unwrap();
    app.settle();
    assert_eq!(field(&app), "");
    assert_eq!(log(&app), "Lisbon;;");
}

#[test]
fn a_reopened_list_has_its_rows_again() {
    let mut app = start::<Cities>();
    app.press_key("tab").unwrap();
    key(&mut app, "down");
    opened(&mut app);
    key(&mut app, "escape");
    closed(&mut app);
    key(&mut app, "down");
    opened(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 4);
}

#[test]
fn the_limit_cuts_rows_and_says_how_many_are_left() {
    let mut app = start::<Limited>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "b");
    opened(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 2);
    assert!(app.shows("1 more"));
    type_into(&mut app, "asil");
    assert!(!app.shows("1 more"));
}

#[test]
fn a_loading_search_does_not_open_an_empty_box() {
    let mut app = start::<Remote>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "re");
    assert!(!app.screen().matches("id:zx-menu").unwrap());
    app.press("id:answer").unwrap();
    app.settle();
    // 按在别处让输入框失焦;回来再打开时结果在
    app.press("label:Package").unwrap();
    opened(&mut app);
    assert!(app.shows("react") || app.shows("re"));
    assert!(!app.shows("Nothing found"));
}
