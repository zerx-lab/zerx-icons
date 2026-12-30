//! `MessageScroller` 的行为:新内容跟到末尾,读者往回翻后停止跟随,按钮回到末尾。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, App, Context, InteractiveElement as _, Modifiers,
    ParentElement as _, Render, ScrollDelta, ScrollEvent, Styled as _, TestAppContext,
    VisualTestContext, Window, div, point, px,
};
use zerx_ui_gpui::*;

struct Host {
    count: Rc<Cell<usize>>,
    ends: Rc<RefCell<Vec<bool>>>,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl gpui::IntoElement {
        let mut content = MessageScrollerContent::new();
        for index in 0..self.count.get() {
            content = content.item(
                MessageScrollerItem::new(("item", index)).child(
                    div()
                        .debug_selector(move || format!("item-{index}"))
                        .h(px(50.)),
                ),
            );
        }
        let ends = self.ends.clone();
        div().flex().flex_col().w(px(300.)).h(px(200.)).child(
            MessageScroller::new("scroller")
                .flex_1()
                .on_at_end_change(move |at_end, _: &mut Window, _: &mut App| {
                    ends.borrow_mut().push(at_end)
                })
                .child(content)
                .child(MessageScrollerButton::new()),
        )
    }
}

fn settle(cx: &mut VisualTestContext) {
    for _ in 0..90 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.update(|window, cx| {
            window.refresh();
            window.simulate_next_frame(cx);
        });
        cx.run_until_parked();
    }
}

/// 末条是否贴着视口底边。
fn last_visible(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    let viewport = cx.debug_bounds("zx-scroller-viewport").unwrap();
    cx.debug_bounds(selector).is_some_and(|item| {
        item.bottom() <= viewport.bottom() + px(1.) && item.bottom() >= viewport.bottom() - px(24.)
    })
}

#[gpui::test]
fn follows_new_content_until_the_reader_scrolls_up(cx: &mut TestAppContext) {
    cx.update(zerx_ui_gpui::init);
    let count = Rc::new(Cell::new(10));
    let ends: Rc<RefCell<Vec<bool>>> = Rc::default();
    let (items, log) = (count.clone(), ends.clone());
    let (_, cx) = cx.add_window_view(|_, _| Host {
        count: items,
        ends: log,
    });
    cx.run_until_parked();
    settle(cx);
    assert!(last_visible(cx, "item-9"), "打开时停在末尾");

    count.set(12);
    settle(cx);
    assert!(last_visible(cx, "item-11"), "新内容跟到末尾");

    let center = cx.debug_bounds("zx-scroller-viewport").unwrap().center();
    cx.simulate_mouse_move(center, None, Modifiers::default());
    cx.simulate_event(ScrollEvent {
        position: center,
        delta: ScrollDelta::Pixels(point(px(0.), px(200.))),
        ..Default::default()
    });
    cx.run_until_parked();
    settle(cx);
    assert_eq!(ends.borrow().last(), Some(&false));

    let before = cx.debug_bounds("item-8").map(|item| item.top());
    count.set(14);
    settle(cx);
    assert_eq!(
        cx.debug_bounds("item-8").map(|item| item.top()),
        before,
        "翻回去后不再被新内容带走"
    );

    let at = cx.debug_bounds("zx-scroller-to-end").unwrap().center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    settle(cx);
    assert!(last_visible(cx, "item-13"));
    assert_eq!(ends.borrow().last(), Some(&true));
}
