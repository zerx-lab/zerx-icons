//! `Table` 的排版测试。

use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _, ParentElement as _, Pixels,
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
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
    cx
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect(selector)
}

fn members(width: f32, size: ZxSize) -> AnyElement {
    div()
        .w(px(width))
        .child(
            Table::new("members")
                .size(size)
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .child(TableHead::new().text("Name"))
                            .child(TableHead::new().text("Role")),
                    ),
                )
                .child(
                    TableBody::new().child(
                        TableRow::new()
                            .index(0)
                            .child(TableCell::new().text("Ada Lovelace"))
                            .child(TableCell::new().text("Product manager")),
                    ),
                ),
        )
        .into_any_element()
}

#[gpui_kit::test]
fn rows_are_36_or_28_and_columns_fill_the_table(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| members(400.0, ZxSize::Default));
    let (first, second) = (bounds(cx, "zx-table-cell-1-0"), bounds(cx, "zx-table-cell-1-1"));
    assert_eq!(first.size.height, px(36.));
    assert!((first.size.width + second.size.width - px(400.)).abs() <= px(1.));
    // 同一列上下对齐,下一行隔着 1px 底边。
    let head = bounds(cx, "zx-table-cell-0-0");
    assert_eq!(head.origin.x, first.origin.x);
    assert_eq!(head.size.width, first.size.width);
    assert_eq!(first.top() - head.top(), px(37.));
    // 富余宽度按内容比例分:内容更长的列更宽。
    assert!(second.size.width > first.size.width);
}

#[gpui_kit::test]
fn compact_rows_are_28(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| members(400.0, ZxSize::Compact));
    assert_eq!(bounds(cx, "zx-table-cell-1-0").size.height, px(28.));
}

#[gpui_kit::test]
fn a_narrow_table_wraps_instead_of_overflowing(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| members(180.0, ZxSize::Default));
    let second = bounds(cx, "zx-table-cell-1-1");
    assert!(second.size.height > px(36.), "{second:?}");
    let first = bounds(cx, "zx-table-cell-1-0");
    assert!(first.size.width + second.size.width <= px(181.));
}

#[gpui_kit::test]
fn the_empty_state_holds_three_rows(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .w(px(400.))
            .child(
                Table::new("empty")
                    .child(TableHeader::new().child(TableRow::new().child(TableHead::new().text("Name"))))
                    .child(TableBody::new().child(TableEmpty::new(1).title("No members yet"))),
            )
            .into_any_element()
    });
    let empty = bounds(cx, "zx-table-empty");
    assert_eq!(empty.size.height, px(110.));
    assert_eq!(empty.size.width, px(400.));
}
