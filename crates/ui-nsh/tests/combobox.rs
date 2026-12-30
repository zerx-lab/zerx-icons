//! Combobox 的行为:过滤与键盘、恢复与清除、多选 chip、新建行、受控值与禁用。

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Environment, Os};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::carousel_dots::JsFn;
use zerx_ui_nsh::combobox::{
    ComboboxValue, ListItemData, combobox, combobox_chips, combobox_content, combobox_empty,
    combobox_input, combobox_list,
};

fn items(names: &[&str]) -> Vec<ListItemData> {
    names.iter().map(|&name| ListItemData::from(name)).collect()
}

fn frameworks() -> Vec<ListItemData> {
    items(&["Next.js", "SvelteKit", "Nuxt", "Remix", "Astro"])
}

fn popup() -> impl IntoElement {
    combobox_content()
        .child(combobox_list())
        .child(combobox_empty().child("Nothing found"))
}

/// 每次变化记成 `a,b;`。
fn note(log: Signal<String>) -> impl Fn(&ComboboxValue) + 'static {
    move |next| {
        let values = next.to_vec();
        let joined: Vec<&str> = values.iter().map(|value| &**value).collect();
        log.update(|log| {
            log.push_str(&joined.join(","));
            log.push(';');
        });
    }
}

#[component]
fn Single() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            combobox()
                .items(frameworks())
                .on_value_change(note(log))
                .child(combobox_input().aria_label("Framework").clearable(true))
                .child(popup()),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn Multiple() -> impl IntoElement {
    let log = signal(String::new());
    view()
        .items_start()
        .w(px(360.0))
        .child(
            combobox()
                .items(frameworks())
                .multiple(true)
                .default_value(Some(ComboboxValue::Many(vec!["Nuxt".into(), "Remix".into()])))
                .on_value_change(note(log))
                .child(combobox_chips().aria_label("Frameworks").clearable(true))
                .child(popup()),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn Hiding() -> impl IntoElement {
    view().items_start().child(
        combobox()
            .items(items(&["Ada", "Ben"]))
            .multiple(true)
            .hide_selected(true)
            .default_value(Some(ComboboxValue::Many(vec!["Ada".into()])))
            .child(combobox_chips().aria_label("Reviewers"))
            .child(
                combobox_content().child(combobox_list()).child(
                    combobox_empty()
                        .all_selected("Everyone is added")
                        .child("Nothing found"),
                ),
            ),
    )
}

#[component]
fn Creating() -> impl IntoElement {
    let labels = signal(items(&["Bug", "Feature"]));
    let log = signal(String::new());
    view()
        .items_start()
        .child(
            combobox()
                .items(move || labels.get())
                .on_create(JsFn::new(move |query: String| {
                    let item = ListItemData::from(query.as_str());
                    labels.update(|labels| labels.push(item.clone()));
                    Some(item)
                }))
                .on_value_change(note(log))
                .child(combobox_input().aria_label("Label"))
                .child(popup()),
        )
        .child(text(move || log.get()).test_id("log"))
}

#[component]
fn Locked() -> impl IntoElement {
    view().items_start().child(
        combobox()
            .items(frameworks())
            .disabled(true)
            .default_value(Some(ComboboxValue::from("Astro")))
            .child(combobox_input().aria_label("Framework"))
            .child(popup()),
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
        .input_text("id:zx-combobox-input")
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

/// 在已有文字后面接着打。
fn type_into(app: &mut Headless, text: &str) {
    app.type_text("id:zx-combobox-input", text).unwrap();
    app.settle();
}

/// 退格删光框内文字。
fn erase(app: &mut Headless) {
    for _ in 0..field(app).chars().count() {
        app.press_key("backspace").unwrap();
    }
    app.settle();
}

fn key(app: &mut Headless, stroke: &str) {
    app.press_key(stroke).unwrap();
    app.settle();
}

#[test]
fn typing_filters_and_enter_picks_the_first_match() {
    let mut app = start::<Single>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "s");
    opened(&mut app);
    assert!(app.shows("Astro"));
    assert!(!app.shows("Remix"), "rows without the query are filtered out");
    type_into(&mut app, "v");
    assert!(!app.shows("Astro"));
    key(&mut app, "enter");
    closed(&mut app);
    assert_eq!(field(&app), "SvelteKit");
    assert_eq!(log(&app), "SvelteKit;");
    // 带着已选值打开时列出全部
    key(&mut app, "down");
    opened(&mut app);
    assert!(app.shows("Remix"));
}

#[test]
fn arrows_loop_through_the_field() {
    let mut app = start::<Single>();
    app.press_key("tab").unwrap();
    key(&mut app, "down");
    opened(&mut app);
    // 首行再往上回到输入框:回车什么也不做
    key(&mut app, "up");
    key(&mut app, "enter");
    assert_eq!(log(&app), "");
    assert!(app.shows("Remix"), "the list stays open");
    // 再往上到末行
    key(&mut app, "up");
    key(&mut app, "enter");
    closed(&mut app);
    assert_eq!(log(&app), "Astro;");
}

#[test]
fn closing_reverts_the_text_and_escape_clears_in_two_steps() {
    let mut app = start::<Single>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "nux");
    opened(&mut app);
    key(&mut app, "enter");
    closed(&mut app);
    type_into(&mut app, "zz");
    opened(&mut app);
    assert!(app.shows("Nothing found"));
    key(&mut app, "escape");
    closed(&mut app);
    assert_eq!(field(&app), "Nuxt", "the text falls back to the selection");
    assert_eq!(log(&app), "Nuxt;");
    key(&mut app, "escape");
    assert_eq!(field(&app), "");
    assert_eq!(log(&app), "Nuxt;;");
}

#[test]
fn emptying_the_text_drops_the_selection_and_the_clear_button_does_too() {
    let mut app = start::<Single>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "remi");
    key(&mut app, "enter");
    erase(&mut app);
    assert_eq!(log(&app), "Remix;;");
    key(&mut app, "escape");
    closed(&mut app);
    type_into(&mut app, "astro");
    key(&mut app, "enter");
    app.press("label:Clear").unwrap();
    app.settle();
    assert_eq!(field(&app), "");
    assert_eq!(log(&app), "Remix;;Astro;;");
}

#[test]
fn a_multiple_pick_closes_only_when_filtered() {
    let mut app = start::<Multiple>();
    app.press_key("tab").unwrap();
    key(&mut app, "down");
    opened(&mut app);
    key(&mut app, "enter");
    assert!(app.shows("Astro"), "an unfiltered pick keeps the list open");
    assert_eq!(log(&app), "Nuxt,Remix,Next.js;");
    type_into(&mut app, "ast");
    key(&mut app, "enter");
    closed(&mut app);
    assert_eq!(field(&app), "");
    assert_eq!(log(&app), "Nuxt,Remix,Next.js;Nuxt,Remix,Next.js,Astro;");
}

#[test]
fn backspace_on_an_empty_field_drops_the_last_chip() {
    let mut app = start::<Multiple>();
    app.press_key("tab").unwrap();
    key(&mut app, "backspace");
    assert_eq!(log(&app), "Nuxt;");
    assert!(!app.shows("Remix"));
}

#[test]
fn chips_are_walked_with_arrows_and_deleted_in_place() {
    let mut app = start::<Multiple>();
    app.press_key("tab").unwrap();
    // 进末个 chip,再往前一个,删掉它:焦点给同位置的下一个
    key(&mut app, "left");
    key(&mut app, "left");
    key(&mut app, "delete");
    assert_eq!(log(&app), "Remix;");
    key(&mut app, "backspace");
    assert_eq!(log(&app), "Remix;;");
    // 没有 chip 了,焦点回到输入框
    key(&mut app, "down");
    opened(&mut app);
    key(&mut app, "enter");
    assert_eq!(log(&app), "Remix;;Next.js;");
}

#[test]
fn typing_or_arrows_on_a_chip_return_to_the_field_and_open_the_list() {
    let mut app = start::<Multiple>();
    app.press_key("tab").unwrap();
    key(&mut app, "left");
    key(&mut app, "down");
    opened(&mut app);
    key(&mut app, "escape");
    closed(&mut app);
    key(&mut app, "left");
    key(&mut app, "s");
    opened(&mut app);
    assert_eq!(field(&app), "s");
}

#[test]
fn a_chip_button_removes_it_and_clear_removes_all() {
    let mut app = start::<Multiple>();
    app.press("label:Remove Nuxt").unwrap();
    app.settle();
    assert_eq!(log(&app), "Remix;");
    app.press("label:Clear").unwrap();
    app.settle();
    assert_eq!(log(&app), "Remix;;");
    assert!(!app.shows("Remix"));
}

#[test]
fn hidden_selections_leave_the_list_and_an_exhausted_list_says_so() {
    let mut app = start::<Hiding>();
    app.press_key("tab").unwrap();
    key(&mut app, "down");
    opened(&mut app);
    assert!(app.shows("Ben"));
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    key(&mut app, "enter");
    assert!(app.shows("Everyone is added"));
    assert!(!app.shows("Nothing found"));
}

#[test]
fn a_query_no_label_matches_can_be_created() {
    let mut app = start::<Creating>();
    app.press_key("tab").unwrap();
    type_into(&mut app, "bug");
    opened(&mut app);
    assert!(!app.shows("Create “bug”"), "an exact label offers no create row");
    erase(&mut app);
    type_into(&mut app, "Docs");
    assert!(app.shows("Create “Docs”"));
    key(&mut app, "enter");
    closed(&mut app);
    assert_eq!(log(&app), "Docs;");
    assert_eq!(field(&app), "Docs");
    key(&mut app, "down");
    opened(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 3);
}

#[test]
fn a_disabled_combobox_does_not_open() {
    let mut app = start::<Locked>();
    assert_eq!(field(&app), "Astro");
    let _ = app.press("label:Open");
    app.press_key("tab").unwrap();
    app.press_key("down").unwrap();
    app.wait(Duration::from_millis(100)).unwrap();
    assert!(!app.shows("Remix"));
}
