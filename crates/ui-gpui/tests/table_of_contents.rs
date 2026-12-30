//! `TableOfContents` 的行为测试:滚动追踪、点击跳转与键盘跳转后的焦点。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Context, InteractiveElement as _, IntoElement as _, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Render, ScrollDelta, ScrollEvent,
    StatefulInteractiveElement as _, Styled as _, TestAppContext, VisualTestContext, Window, div,
    point, px,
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

const SECTIONS: [&str; 4] = ["intro", "setup", "usage", "faq"];

fn open(cx: &mut TestAppContext) -> (&mut VisualTestContext, TableOfContentsScroll, Log) {
    let log = Log::default();
    let scroll = TableOfContentsScroll::default();
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view({
        let log = log.clone();
        let scroll = scroll.clone();
        move |_, _| {
            Host(Box::new(move |_, _| {
                let log = log.clone();
                let article = div()
                    .id("article")
                    .absolute()
                    .top_0()
                    .left(px(120.))
                    .w(px(360.))
                    .h(px(400.))
                    .overflow_y_scroll()
                    .track_scroll(scroll.handle())
                    .children(SECTIONS.map(|id| {
                        div()
                            .h(px(300.))
                            .flex_none()
                            .child(TableOfContentsAnchor::new(id, &scroll).child(id))
                    }));
                let toc = TableOfContents::new("toc", &scroll)
                    .items(SECTIONS.map(|id| TocItem::new(id, id)))
                    .on_active_change(move |id, _, _| {
                        log.borrow_mut()
                            .push(id.map(ToString::to_string).unwrap_or_default())
                    });
                div()
                    .relative()
                    .w(px(500.))
                    .h(px(400.))
                    .child(article)
                    .child(div().absolute().top(px(150.)).left(px(20.)).child(toc))
                    .into_any_element()
            }))
        }
    });
    settle(cx);
    log.borrow_mut().clear();
    (cx, scroll, log)
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..60 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    settle(cx);
}

/// 章节标题离正文顶边的距离。
fn heading_offset(cx: &mut VisualTestContext, scroll: &TableOfContentsScroll) -> f32 {
    f32::from(cx.update(|_, _| scroll.handle().offset().y))
}

#[gpui::test]
fn toc_reports_the_section_scrolled_into_view(cx: &mut TestAppContext) {
    let (cx, _, log) = open(cx);
    cx.simulate_event(ScrollEvent {
        position: point(px(300.), px(200.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(-600.))),
        ..Default::default()
    });
    settle(cx);
    assert_eq!(log.borrow().last().map(String::as_str), Some("usage"));
}

#[gpui::test]
fn toc_click_on_an_entry_scrolls_to_its_section(cx: &mut TestAppContext) {
    let (cx, scroll, log) = open(cx);
    let rail = cx
        .debug_bounds("zx-toc-rail")
        .expect("轨道应当在画面上")
        .center();
    cx.simulate_mouse_move(rail, None, Modifiers::default());
    settle(cx);
    let link = cx
        .debug_bounds("zx-toc-link-usage")
        .expect("悬停后列表应当展开")
        .center();
    cx.simulate_mouse_move(link, None, Modifiers::default());
    cx.simulate_click(link, Modifiers::default());
    settle(cx);
    // 标题顶边停在容器顶下方 24 处。
    assert!((heading_offset(cx, &scroll) + 576.).abs() < 1.);
    assert_eq!(log.borrow().as_slice(), ["usage"]);
}

#[gpui::test]
fn toc_keyboard_jump_hands_focus_to_the_heading(cx: &mut TestAppContext) {
    let (cx, scroll, log) = open(cx);
    cx.update(|window, cx| window.focus_next(cx));
    settle(cx);
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(log.borrow().as_slice(), ["setup"]);
    let focused = cx.update(|window, _| {
        scroll
            .anchor_focus("setup")
            .is_some_and(|focus| focus.is_focused(window))
    });
    assert!(focused);
}
