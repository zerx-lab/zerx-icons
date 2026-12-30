//! `Badge` 的布局行为:尺寸跟随区域、窄处截断、RTL 镜像。

use gpui_kit::base::LayoutDirection;
use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _,
    ParentElement as _, Pixels, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .flex()
            .flex_col()
            .items_start()
            .size_full()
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

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("部件应当在画面上")
}

/// 放在给定宽度的 flex 行里。
fn boxed(width: f32, badge: Badge) -> AnyElement {
    div().flex().w(px(width)).child(badge).into_any_element()
}

#[gpui::test]
fn badge_size_follows_scope(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| scoped(Badge::new("Docs")).size(ZxSize::Compact).into_any_element());
    assert_eq!(part(cx, "zx-badge").size.height, px(20.));
}

#[gpui::test]
fn badge_ghost_has_no_side_padding(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        boxed(200., Badge::new("Passed").variant(BadgeVariant::Ghost))
    });
    let root = part(cx, "zx-badge");
    assert_eq!(part(cx, "zx-badge-dot").left(), root.left(), "圆点与列边缘对齐");
    assert_eq!(part(cx, "zx-badge-label").right(), root.right());
}

#[gpui::test]
fn badge_truncates_label_keeps_dot(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        boxed(
            80.,
            Badge::new("A very long status label that cannot fit").variant(BadgeVariant::Dot),
        )
    });
    let root = part(cx, "zx-badge");
    assert!(root.size.width <= px(80.));
    assert_eq!(root.size.height, px(24.), "单行");
    assert_eq!(part(cx, "zx-badge-dot").size.width, px(7.));
    assert!(part(cx, "zx-badge-label").right() <= root.right());
}

#[gpui::test]
fn badge_rtl_dot_at_start(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        boxed(200., Badge::new("Docs").variant(BadgeVariant::Dot))
    });
    assert!(part(cx, "zx-badge-dot").left() < part(cx, "zx-badge-label").left());
    cx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        window.refresh();
    });
    cx.run_until_parked();
    assert!(part(cx, "zx-badge-dot").left() > part(cx, "zx-badge-label").left());
}
