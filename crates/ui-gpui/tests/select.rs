//! `Select` 的行为测试:指针、键盘、禁用与受控值。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, MouseButton,
    ParentElement as _, Pixels, Point, Render, Styled as _, TestAppContext, VisualTestContext,
    Window, div, px,
};
use zerx_ui_gpui::*;

type Log = Rc<RefCell<Vec<String>>>;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .p(px(20.))
            .child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    settle(cx);
    cx
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn center(cx: &mut VisualTestContext, selector: &'static str) -> Point<Pixels> {
    cx.debug_bounds(selector).expect(selector).center()
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = center(cx, selector);
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    settle(cx);
}

fn keys(cx: &mut VisualTestContext, keystrokes: &str) {
    cx.simulate_keystrokes(keystrokes);
    settle(cx);
}

/// Enter 与 Space 在菜单行上的点击在松开时触发,要成对发送。
fn tap(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = gpui::Keystroke::parse(key).unwrap();
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    settle(cx);
}

fn entries(log: &Log) -> Vec<String> {
    log.borrow().clone()
}

fn fruit(log: &Log) -> Select {
    let log = log.clone();
    Select::new("fruit")
        .on_value_change(move |value, _, _| log.borrow_mut().push(value.to_owned()))
        .child(SelectTrigger::new().aria_label("Fruit"))
        .child(
            SelectContent::new()
                .child(SelectItem::new("apple", "Apple"))
                .child(SelectItem::new("banana", "Banana").disabled(true))
                .child(SelectItem::new("apricot", "Apricot"))
                .child(SelectItem::new("avocado", "Avocado")),
        )
}

#[gpui_kit::test]
fn clicking_a_row_picks_it_and_closes(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| fruit(&log).into_any_element()
    });
    click(cx, "zx-select-trigger");
    assert!(shown(cx, "zx-menu-panel"));
    click(cx, "zx-menu-row-apricot");
    assert_eq!(entries(&log), ["apricot"]);
    assert!(!shown(cx, "zx-menu-panel"));
    // 焦点回到触发器:回车能再次打开。
    keys(cx, "down");
    assert!(shown(cx, "zx-menu-panel"));
}

#[gpui_kit::test]
fn disabled_rows_are_skipped_and_not_pickable(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| fruit(&log).into_any_element()
    });
    click(cx, "zx-select-trigger");
    click(cx, "zx-menu-row-banana");
    assert!(entries(&log).is_empty());
    assert!(shown(cx, "zx-menu-panel"));
    keys(cx, "escape");
    assert!(!shown(cx, "zx-menu-panel"));

    keys(cx, "down");
    keys(cx, "down");
    tap(cx, "enter");
    assert_eq!(entries(&log), ["apricot"]);
}

#[gpui_kit::test]
fn typing_on_the_closed_trigger_changes_the_value(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| fruit(&log).into_any_element()
    });
    click(cx, "zx-select-trigger");
    keys(cx, "escape");
    cx.simulate_input("av");
    settle(cx);
    assert_eq!(entries(&log).last().map(String::as_str), Some("avocado"));
    assert!(!shown(cx, "zx-menu-panel"));
}

#[gpui_kit::test]
fn controlled_value_only_moves_with_the_owner(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| fruit(&log).value("apple").into_any_element()
    });
    click(cx, "zx-select-trigger");
    keys(cx, "escape");
    for _ in 0..2 {
        cx.simulate_input("a");
        cx.executor().advance_clock(Duration::from_secs(2));
        settle(cx);
    }
    // 值没被改,两次都从 Apple 往后找。
    assert_eq!(entries(&log), ["apricot", "apricot"]);
}

#[gpui_kit::test]
fn disabled_select_does_not_open(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| fruit(&log).disabled(true).into_any_element()
    });
    click(cx, "zx-select-trigger");
    assert!(!shown(cx, "zx-menu-panel"));
}

#[gpui_kit::test]
fn field_label_focuses_the_trigger(cx: &mut TestAppContext) {
    let log = Log::default();
    let cx = open(cx, {
        let log = log.clone();
        move |_, _| {
            Field::new("field")
                .w(px(240.))
                .child(FieldLabel::new("Fruit of the day").html_for("fruit"))
                .child(fruit(&log))
                .into_any_element()
        }
    });
    let trigger = cx.debug_bounds("zx-select-trigger").expect("trigger");
    assert_eq!(trigger.size.width, px(240.), "触发器和字段一样宽");
    // 标签在触发器上方,点它左上角。
    cx.simulate_click(
        gpui::point(trigger.left() + px(4.), px(26.)),
        Modifiers::default(),
    );
    settle(cx);
    assert!(!shown(cx, "zx-menu-panel"));
    keys(cx, "down");
    assert!(shown(cx, "zx-menu-panel"));
}
