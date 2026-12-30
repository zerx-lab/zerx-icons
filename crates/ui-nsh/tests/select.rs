//! Select 的行为:开合与确认停留、键盘、打字换值、受控值、禁用与字段标签。

use std::time::Duration;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Environment, Os};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::field::{field, field_label};
use zerx_ui_nsh::select::{select, select_content, select_item, select_trigger};

fn fruit(value: &'static str, label: &'static str) -> impl IntoElement {
    select_item().value(value).label(label)
}

fn fruits() -> impl IntoElement {
    select_content()
        .child(fruit("apple", "Apple"))
        .child(fruit("banana", "Banana"))
        .child(select_item().value("blueberry").label("Blueberry").disabled(true))
        .child(fruit("cherry", "Cherry"))
}

/// 值与开合记在屏幕上给测试读。
#[component]
fn Basic() -> impl IntoElement {
    let value = signal(String::new());
    let open = signal(String::new());
    view()
        .items_start()
        .child(
            select()
                .on_value_change(move |next: &SharedString| {
                    value.update(|value| value.push_str(&format!("{next};")));
                })
                .on_open_change(move |next: &bool| {
                    open.update(|open| open.push_str(if *next { "open;" } else { "close;" }));
                })
                .child(select_trigger().aria_label("Fruit").placeholder("Pick a fruit"))
                .child(fruits()),
        )
        .child(text(move || value.get()).test_id("values"))
        .child(text(move || open.get()).test_id("open"))
}

/// 父级只接受 Banana。
#[component]
fn Controlled() -> impl IntoElement {
    let value = signal(SharedString::from("cherry"));
    view().items_start().child(
        select()
            .value(move || Some(value.get()))
            .on_value_change(move |next: &SharedString| {
                if next == "banana" {
                    value.set(next.clone());
                }
            })
            .child(select_trigger().aria_label("Fruit"))
            .child(fruits()),
    )
}

#[component]
fn Locked() -> impl IntoElement {
    view().items_start().child(
        select()
            .disabled(true)
            .default_value("apple")
            .child(select_trigger().aria_label("Fruit"))
            .child(fruits()),
    )
}

#[component]
fn Labelled() -> impl IntoElement {
    view().w(px(300.0)).child(
        field()
            .child(field_label().html_for("dept").child("Department"))
            .child(
                select()
                    .child(select_trigger().id("dept"))
                    .child(fruits()),
            ),
    )
}

fn start<T: Component>(ready: &str) -> Headless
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
    app.wait_for(ready).unwrap();
    app.settle();
    app
}

fn read(app: &Headless, id: &str) -> String {
    // 空文字匹配不到任何内容
    app.screen()
        .match_texts(&format!("id:{id}"))
        .unwrap()
        .pop()
        .unwrap_or_default()
}

fn closed(app: &mut Headless) {
    app.wait_for_gone("id:zx-menu", Duration::from_secs(2))
        .unwrap();
}

/// Tab 到字段,按 `key` 打开。
fn open_with(app: &mut Headless, key: &str) {
    app.press_key("tab").unwrap();
    app.press_key(key).unwrap();
    app.wait_for("id:zx-menu").unwrap();
    app.settle();
}

#[test]
fn a_pick_applies_at_once_and_the_list_closes_after_a_moment() {
    let mut app = start::<Basic>("Pick a fruit");
    app.press("label:Fruit").unwrap();
    app.wait_for("Cherry").unwrap();
    app.press("Cherry").unwrap();
    assert_eq!(read(&app, "values"), "cherry;");
    app.wait(Duration::from_millis(100)).unwrap();
    assert!(app.shows("Banana"), "the list lingers to show the check");
    closed(&mut app);
    assert!(app.shows("Cherry"), "the field shows the pick");
    assert_eq!(read(&app, "open"), "open;close;");
    // 焦点回到字段:回车能再打开
    app.press_key("enter").unwrap();
    app.wait_for("id:zx-menu").unwrap();
}

#[test]
fn arrows_start_on_the_picked_row_skip_disabled_and_stop_at_the_ends() {
    let mut app = start::<Basic>("Pick a fruit");
    open_with(&mut app, "down");
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    closed(&mut app);
    assert_eq!(read(&app, "values"), "banana;");

    app.press_key("up").unwrap();
    app.wait_for("id:zx-menu").unwrap();
    app.settle();
    // 从已选的 Banana 起,跳过禁用的 Blueberry
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.press_key("enter").unwrap();
    closed(&mut app);
    assert_eq!(read(&app, "values"), "banana;cherry;");

    app.press_key("enter").unwrap();
    app.wait_for("id:zx-menu").unwrap();
    app.settle();
    app.press_key("home").unwrap();
    app.press_key("up").unwrap();
    app.press_key("enter").unwrap();
    closed(&mut app);
    assert_eq!(read(&app, "values"), "banana;cherry;apple;");
}

#[test]
fn escape_closes_at_once_without_changing_the_value() {
    let mut app = start::<Basic>("Pick a fruit");
    open_with(&mut app, "enter");
    app.press_key("down").unwrap();
    app.press_key("escape").unwrap();
    closed(&mut app);
    assert_eq!(read(&app, "values"), "");
}

#[test]
fn typing_on_the_closed_field_changes_the_value() {
    let mut app = start::<Basic>("Pick a fruit");
    app.press_key("tab").unwrap();
    app.press_char("c").unwrap();
    app.wait_for("Cherry").unwrap();
    assert!(!app.shows("Apple"), "typing does not open the list");
    app.wait(Duration::from_millis(600)).unwrap();
    app.press_char("b").unwrap();
    app.wait_for("Banana").unwrap();
    // 连续敲同一个字母轮换时跳过禁用的 Blueberry
    app.press_char("b").unwrap();
    assert_eq!(read(&app, "values"), "cherry;banana;");
}

#[test]
fn a_controlled_value_stays_until_the_parent_accepts_it() {
    let mut app = start::<Controlled>("Cherry");
    app.press("label:Fruit").unwrap();
    app.wait_for("Apple").unwrap();
    app.press("Apple").unwrap();
    closed(&mut app);
    assert!(app.shows("Cherry"));
    assert!(!app.shows("Apple"));
    app.press("label:Fruit").unwrap();
    app.wait_for("Banana").unwrap();
    app.press("Banana").unwrap();
    closed(&mut app);
    assert!(app.shows("Banana"));
}

#[test]
fn a_disabled_row_cannot_be_picked_and_a_disabled_select_does_not_open() {
    let mut app = start::<Basic>("Pick a fruit");
    app.press("label:Fruit").unwrap();
    app.wait_for("Blueberry").unwrap();
    let _ = app.press("Blueberry");
    app.wait(Duration::from_millis(400)).unwrap();
    assert_eq!(read(&app, "values"), "");
    assert!(app.shows("Banana"), "the list stays open");

    let mut app = start::<Locked>("Apple");
    let _ = app.press("label:Fruit");
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.press_char("c").unwrap();
    app.wait(Duration::from_millis(100)).unwrap();
    assert!(!app.shows("Banana"));
    assert!(app.shows("Apple"));
}

#[test]
fn the_field_label_names_the_trigger() {
    let mut app = start::<Labelled>("Department");
    app.press("label:Department").unwrap();
    app.wait_for("Apple").unwrap();
    app.press("Apple").unwrap();
    closed(&mut app);
    assert!(app.shows("Apple"));
}

