//! `Input` 的行为测试:回放指针与键盘输入。

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child(div().w(px(320.)).child((self.0)(window, cx)))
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

fn element(cx: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
    cx.update(|window, _| find(window, &[], &id.into()).expect("元素应当在画面上"))
}

fn click(cx: &mut VisualTestContext, id: &'static str) {
    let at = element(cx, id).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    cx.run_until_parked();
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    cx.run_until_parked();
}

/// 带主修饰键的组合。
fn primary(key: &str) -> String {
    let modifier = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    format!("{modifier}-{key}")
}

fn value(cx: &mut VisualTestContext, id: &'static str) -> String {
    element(cx, id).value().unwrap_or_default().to_owned()
}

type Log = Rc<RefCell<Vec<String>>>;

fn record(log: &Log) -> impl Fn(&str, &mut Window, &mut App) + 'static {
    let log = log.clone();
    move |value, _, _| log.borrow_mut().push(value.to_owned())
}

#[gpui::test]
fn typing_edits_and_keeps_clipboard_and_undo(cx: &mut TestAppContext) {
    let changes = Log::default();
    let submits = Log::default();
    let (change, submit) = (changes.clone(), submits.clone());
    let cx = open(cx, move |_, _| {
        Input::new("name")
            .aria_label("Name")
            .on_value_change(record(&change))
            .on_submit(record(&submit))
            .into_any_element()
    });
    assert_eq!(element(cx, "name").label(), Some("Name"));

    click(cx, "name");
    assert_eq!(element(cx, "name").focused(), Some(true));
    type_text(cx, "ada");
    assert_eq!(value(cx, "name"), "ada");
    assert_eq!(changes.borrow().last().map(String::as_str), Some("ada"));

    keys(cx, &primary("a"));
    keys(cx, &primary("c"));
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()),
        Some("ada".to_owned())
    );
    keys(cx, "backspace");
    assert_eq!(value(cx, "name"), "");
    keys(cx, &primary("z"));
    assert_eq!(value(cx, "name"), "ada");

    // 测试平台把未拦下的回车再当作文字 "\n" 插入,会顶掉选区;先收起选区。
    keys(cx, "right");
    keys(cx, "enter");
    assert_eq!(*submits.borrow(), ["ada"]);
}

#[gpui::test]
fn controlled_value_wins_over_typing(cx: &mut TestAppContext) {
    let changes = Log::default();
    let change = changes.clone();
    let cx = open(cx, move |_, _| {
        Input::new("locked")
            .value("fixed")
            .on_value_change(record(&change))
            .into_any_element()
    });
    click(cx, "locked");
    type_text(cx, "x");
    assert!(!changes.borrow().is_empty(), "编辑要报给父级");
    assert_eq!(value(cx, "locked"), "fixed", "父级没收下就退回去");
}

#[gpui::test]
fn disabled_input_ignores_pointer(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Input::new("off")
            .default_value("kept")
            .disabled(true)
            .into_any_element()
    });
    click(cx, "off");
    assert_ne!(element(cx, "off").focused(), Some(true));
    type_text(cx, "x");
    assert_eq!(value(cx, "off"), "kept");
}

#[gpui::test]
fn readonly_focuses_but_rejects_typing(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Input::new("ro")
            .default_value("kept")
            .read_only(true)
            .into_any_element()
    });
    click(cx, "ro");
    assert_eq!(element(cx, "ro").focused(), Some(true));
    type_text(cx, "x");
    keys(cx, "backspace");
    assert_eq!(value(cx, "ro"), "kept");
}

#[gpui::test]
fn sizes_follow_prop_and_context(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .child(Input::new("regular"))
            .child(Input::new("small").size(ZxSize::Compact))
            .child(scoped(Input::new("scoped")).size(ZxSize::Compact))
            .into_any_element()
    });
    let height = |cx: &mut VisualTestContext, id| element(cx, id).bounds().size.height;
    assert_eq!(height(cx, "regular"), px(36.));
    assert_eq!(height(cx, "small"), px(28.));
    assert_eq!(height(cx, "scoped"), px(28.));
    assert_eq!(element(cx, "regular").bounds().size.width, px(320.));
}

fn seats(min: Option<f64>, max: Option<f64>, step: Option<f64>, start: &'static str, log: &Log) -> impl Fn(&mut Window, &mut App) -> AnyElement + 'static {
    let log = log.clone();
    move |_, _| {
        Input::new("seats")
            .input_type(InputType::Number)
            .default_value(start)
            .min(min)
            .max(max)
            .step(step)
            .on_value_change(record(&log))
            .into_any_element()
    }
}

#[gpui::test]
fn number_steps_on_grid_and_clamps(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(Some(0.), Some(12.), Some(5.), "2", &log));
    click(cx, "Increase");
    assert_eq!(value(cx, "seats"), "5", "先对齐到网格的下一格");
    click(cx, "Increase");
    click(cx, "Increase");
    assert_eq!(value(cx, "seats"), "10", "上限不在网格上时停在最后一格");
    click(cx, "Decrease");
    assert_eq!(value(cx, "seats"), "5");
    assert_eq!(*log.borrow(), ["5", "10", "5"], "步进和手打一样报值");
}

#[gpui::test]
fn number_arrow_keys_step_and_any_is_one(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, seats(None, None, None, "1.5", &log));
    click(cx, "seats");
    keys(cx, "up");
    assert_eq!(value(cx, "seats"), "2.5");
    keys(cx, "down");
    keys(cx, "down");
    assert_eq!(value(cx, "seats"), "0.5");
}

#[gpui::test]
fn number_buttons_keep_focus_and_respect_lock(cx: &mut TestAppContext) {
    let locked = Rc::new(Cell::new(false));
    let lock = locked.clone();
    let cx = open(cx, move |_, _| {
        Input::new("seats")
            .input_type(InputType::Number)
            .default_value("3")
            .read_only(lock.get())
            .into_any_element()
    });
    click(cx, "seats");
    click(cx, "Increase");
    assert_eq!(value(cx, "seats"), "4");
    assert_eq!(element(cx, "seats").focused(), Some(true), "焦点留在框里");

    locked.set(true);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    click(cx, "Increase");
    keys(cx, "up");
    assert_eq!(value(cx, "seats"), "4");
}

#[gpui::test]
fn number_field_rejects_letters(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Input::new("seats")
            .input_type(InputType::Number)
            .into_any_element()
    });
    click(cx, "seats");
    for text in ["-", "1", "a", ".", "5", "."] {
        type_text(cx, text);
    }
    assert_eq!(value(cx, "seats"), "-1.5");
}

#[gpui::test]
fn file_input_opens_dialog_and_reports_files(cx: &mut TestAppContext) {
    let picked = Rc::new(RefCell::new(Vec::<PathBuf>::new()));
    let store = picked.clone();
    let cx = open(cx, move |_, _| {
        let store = store.clone();
        Input::new("file")
            .input_type(InputType::File)
            .aria_label("Attachment")
            .on_files_change(move |files, _, _| *store.borrow_mut() = files.to_vec())
            .into_any_element()
    });
    click(cx, "file");
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| Some(vec![PathBuf::from("/tmp/report.pdf")]));
    cx.run_until_parked();
    assert_eq!(*picked.borrow(), [PathBuf::from("/tmp/report.pdf")]);
}
