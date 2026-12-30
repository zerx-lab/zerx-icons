//! `Field` 一族的行为测试:标签与卡片点击、错误文字。

use std::cell::RefCell;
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

fn element(cx: &mut VisualTestContext, id: impl Into<gpui::ElementId>) -> ElementSnapshot {
    let id = id.into();
    cx.update(|window, _| find(window, &[], &id).expect("元素应当在画面上"))
}

fn label(cx: &mut VisualTestContext, target: &'static str) -> ElementSnapshot {
    element(cx, (gpui::ElementId::from(target), "zx-field-label"))
}

fn click_label(cx: &mut VisualTestContext, target: &'static str) {
    let at = label(cx, target).bounds().center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

type Log = Rc<RefCell<Vec<bool>>>;

fn record(log: &Log) -> impl Fn(bool, &mut Window, &mut App) + 'static {
    let log = log.clone();
    move |checked, _, _| log.borrow_mut().push(checked)
}

#[gpui::test]
fn label_focuses_its_input_and_names_it(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .child(
                Field::new("name-field")
                    .child(FieldLabel::new("Username").html_for("name"))
                    .child(Input::new("name")),
            )
            .child(
                Field::new("off-field")
                    .child(FieldLabel::new("Workspace").html_for("off"))
                    .child(Input::new("off").disabled(true)),
            )
            .into_any_element()
    });
    assert_eq!(element(cx, "name").label(), Some("Username"));

    click_label(cx, "name");
    assert_eq!(element(cx, "name").focused(), Some(true));

    click_label(cx, "off");
    assert_ne!(element(cx, "off").focused(), Some(true));
}

#[gpui::test]
fn label_toggles_checkbox_once(cx: &mut TestAppContext) {
    let log = Log::default();
    let store = log.clone();
    let cx = open(cx, move |_, _| {
        Field::new("terms-field")
            .orientation(FieldOrientation::Horizontal)
            .child(Checkbox::new("terms").on_checked_change(record(&store)))
            .child(FieldLabel::new("Accept terms").html_for("terms"))
            .into_any_element()
    });
    assert_eq!(element(cx, "terms").label(), Some("Accept terms"));

    click_label(cx, "terms");
    assert_eq!(element(cx, "terms").checked(), Some(true));
    click_label(cx, "terms");
    assert_eq!(element(cx, "terms").checked(), Some(false));
    assert_eq!(*log.borrow(), [true, false]);
}

#[gpui::test]
fn choice_card_toggles_from_anywhere_exactly_once(cx: &mut TestAppContext) {
    let log = Log::default();
    let store = log.clone();
    let cx = open(cx, move |_, _| {
        FieldLabel::card(
            Field::new("k8s-field")
                .orientation(FieldOrientation::Horizontal)
                .content(
                    FieldContent::new()
                        .child(FieldTitle::new("Kubernetes"))
                        .child(FieldDescription::new("Run GPU workloads.")),
                )
                .child(Checkbox::new("k8s").on_checked_change(record(&store))),
        )
        .html_for("k8s")
        .into_any_element()
    });

    // 卡片空白处。
    let card = element(cx, (gpui::ElementId::from("k8s-field"), "zx-field-card")).bounds();
    cx.simulate_click(card.origin + gpui::point(px(4.), px(4.)), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(*log.borrow(), [true]);

    // 控件自身:不能再被卡片触发第二次。
    let control = element(cx, "k8s").bounds().center();
    cx.simulate_click(control, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(*log.borrow(), [true, false]);

    // 卡片里的复选框回车也能切换。
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    let keystroke = gpui::Keystroke::parse("enter").unwrap();
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    cx.run_until_parked();
    assert_eq!(*log.borrow(), [true, false, true]);
}

#[gpui::test]
fn errors_are_deduplicated_and_empty_ones_render_nothing(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .child(FieldError::new(["Required", "", "Required", "Too short"]).id("some"))
            .child(FieldError::new(Vec::<&str>::new()).id("none"))
            .child(FieldError::new([""]).id("blank"))
            .into_any_element()
    });
    assert_eq!(element(cx, "some").label(), Some("Required Too short"));
    for id in ["none", "blank"] {
        assert!(cx.update(|window, _| find(window, &[], &id.into()).is_none()));
    }
}
