//! `Card` 的行为:整卡与卡内按钮的点击、键盘顺序、分隔线、关闭按钮。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _,
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Pixels, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, point, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(520.))
            .child((self.0)(window, cx))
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

fn frame(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("部件应当在画面上")
}

fn click(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn hover(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
}

/// 移到下一个可聚焦元素并按 `key`,返回这期间的回调记录。
fn next(cx: &mut VisualTestContext, log: &Log, key: &'static str) -> Vec<&'static str> {
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    cx.run_until_parked();
    log.borrow_mut().drain(..).collect()
}

type Log = Rc<RefCell<Vec<&'static str>>>;

fn record(log: &Log, name: &'static str) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + use<> {
    let log = log.clone();
    move |_, _, _| log.borrow_mut().push(name)
}

fn head(title: &'static str) -> CardHeader {
    CardHeader::new()
        .child(CardTitle::new(title))
        .child(CardDescription::new("Description"))
}

#[gpui::test]
fn card_button_click_does_not_activate_card(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, move |_, _| {
        Card::new("a")
            .on_click(record(&calls, "card"))
            .child(head("A"))
            .child(
                CardFooter::new().child(
                    CardButton::new("start")
                        .text("Start")
                        .on_click(record(&calls, "start")),
                ),
            )
            .into_any_element()
    });

    let button = part(cx, "zx-card-button-start").center();
    click(cx, button);
    assert_eq!(*log.borrow(), ["start"]);

    log.borrow_mut().clear();
    let title = part(cx, "zx-card-title").center();
    click(cx, title);
    assert_eq!(*log.borrow(), ["card"], "正文上的点击落到整卡");
}

#[gpui::test]
fn card_disabled_has_no_overlay_but_buttons_keep_keyboard(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, move |_, _| {
        Card::new("a")
            .disabled(true)
            .on_click(record(&calls, "card"))
            .child(head("A"))
            .child(
                CardFooter::new().child(
                    CardButton::new("start")
                        .text("Start")
                        .on_click(record(&calls, "start")),
                ),
            )
            .into_any_element()
    });

    assert!(cx.debug_bounds("zx-card-overlay-a").is_none());
    let button = part(cx, "zx-card-button-start").center();
    click(cx, button);
    assert!(log.borrow().is_empty(), "禁用卡不接收指针");
    assert_eq!(next(cx, &log, "enter"), ["start"]);
}

#[gpui::test]
fn card_tab_order_follows_dom(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, move |_, _| {
        let dismissed = calls.clone();
        CardGroup::new("group")
            .child(
                Card::new("a")
                    .on_click(record(&calls, "a"))
                    .dismissible(true)
                    .on_dismiss(move |_, _| dismissed.borrow_mut().push("dismiss"))
                    .child(head("A"))
                    .child(
                        CardFooter::new()
                            .child(
                                CardButton::new("one")
                                    .text("One")
                                    .on_click(record(&calls, "one")),
                            )
                            .child(
                                CardButton::new("two")
                                    .text("Two")
                                    .on_click(record(&calls, "two")),
                            ),
                    ),
            )
            .child(Card::new("b").on_click(record(&calls, "b")).child(head("B")))
            .into_any_element()
    });

    let order: Vec<_> = (0..5).map(|_| next(cx, &log, "enter")).collect();
    assert_eq!(
        order,
        [["a"], ["one"], ["two"], ["dismiss"], ["b"]].map(Vec::from)
    );
}

#[gpui::test]
fn card_link_ignores_space(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, move |_, _| {
        Card::new("a")
            .href("https://example.com")
            .on_click(record(&calls, "a"))
            .child(head("A"))
            .into_any_element()
    });
    assert!(next(cx, &log, "space").is_empty());
    assert_eq!(next(cx, &log, "enter"), ["a"]);
}

#[gpui::test]
fn card_dividers_hide_around_active_and_selected(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(None::<usize>));
    let current = selected.clone();
    let cx = open(cx, move |_, _| {
        CardGroup::new("group")
            .columns(2)
            .children(["a", "b", "c", "d", "e"].into_iter().enumerate().map(|(i, id)| {
                Card::new(id)
                    .on_click(|_, _, _| {})
                    .selected(current.get() == Some(i))
                    .child(head(id))
            }))
            .into_any_element()
    });
    let lines = |cx: &mut VisualTestContext| {
        [
            "zx-card-divider-bottom-a",
            "zx-card-divider-bottom-b",
            "zx-card-divider-bottom-c",
            "zx-card-divider-bottom-d",
            "zx-card-divider-bottom-e",
            "zx-card-divider-end-a",
            "zx-card-divider-end-c",
            "zx-card-divider-end-e",
        ]
        .map(|name| cx.debug_bounds(name).is_some())
    };
    // 末行没有下线;末列和落单的末张没有右线。
    assert_eq!(
        lines(cx),
        [true, true, true, true, false, true, true, false]
    );

    let c = part(cx, "zx-card-overlay-c").center();
    hover(cx, c);
    assert_eq!(
        lines(cx),
        [false, true, false, true, false, true, false, false],
        "亮着的卡四周不画线"
    );

    hover(cx, point(px(515.), px(900.)));
    selected.set(Some(1));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert_eq!(
        lines(cx),
        [true, false, true, true, false, false, true, false],
        "选中卡四周不画线"
    );
}

#[gpui::test]
fn card_group_layout_and_selected_title_does_not_reflow(cx: &mut TestAppContext) {
    let selected = Rc::new(Cell::new(false));
    let current = selected.clone();
    let cx = open(cx, move |_, _| {
        CardGroup::new("group")
            .columns(2)
            .separated(true)
            .children(["a", "b"].map(|id| {
                Card::new(id)
                    .on_click(|_, _, _| {})
                    .selected(id == "a" && current.get())
                    .child(head("A rather long title that wraps onto a second line for sure"))
            }))
            .into_any_element()
    });
    let (a, b) = (part(cx, "zx-card-a"), part(cx, "zx-card-b"));
    assert_eq!(b.left() - a.right(), px(8.));
    assert_eq!(a.size.width, b.size.width);
    assert!(cx.debug_bounds("zx-card-divider-end-a").is_none(), "分离时不画分隔线");

    selected.set(true);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    assert_eq!(part(cx, "zx-card-a"), a);
}

#[gpui::test]
fn card_dismiss_reveals_on_hover_and_keeps_card_click_apart(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, move |_, _| {
        let dismissed = calls.clone();
        CardGroup::new("group")
            .orientation(CardOrientation::Inline)
            .child(
                Card::new("a")
                    .on_click(record(&calls, "a"))
                    .dismissible(true)
                    .on_dismiss(move |_, _| dismissed.borrow_mut().push("dismiss"))
                    .child(head("A")),
            )
            .into_any_element()
    });
    let header = part(cx, "zx-card-header");
    let dismiss = part(cx, "zx-card-dismiss-a").center();
    click(cx, dismiss);
    frame(cx, 100);
    assert_eq!(*log.borrow(), ["dismiss"]);
    assert_eq!(
        part(cx, "zx-card-header").size.width,
        header.size.width,
        "头部盒子不变,只是给 ✕ 让出内边距"
    );
}

#[gpui::test]
fn card_metrics_compact_follows_size(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Card::new("a")
            .size(ZxSize::Compact)
            .child(head("A"))
            .into_any_element()
    });
    // 上内边距 12 + 标题 18 + 间距 4 + 描述 18 + 下内边距 12。
    assert_eq!(part(cx, "zx-card-a").size.height, px(64.));
}
