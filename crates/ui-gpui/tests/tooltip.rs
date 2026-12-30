//! `Tooltip` 的行为测试:量几何、回放输入,时间由测试时钟推进。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Axis, Bounds, Context, Div, InteractiveElement as _,
    IntoElement as _, Modifiers, ParentElement as _, Pixels, Point, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px, size,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div().size_full().relative().child((self.0)(window, cx))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    cx
}

fn frame(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

/// 走过足够多帧,让滑动和进退场落定。
fn settle(cx: &mut VisualTestContext) {
    for _ in 0..40 {
        frame(cx, 16);
    }
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn hover(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.run_until_parked();
}

fn leave(cx: &mut VisualTestContext) {
    hover(cx, point(px(780.), px(580.)));
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("部件应当在画面上")
}

fn bubble(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds("zx-tooltip-bubble")
}

fn shown(cx: &mut VisualTestContext) -> Bounds<Pixels> {
    bubble(cx).expect("气泡应当在画面上")
}

fn near(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() <= px(0.5)
}

fn target(selector: &'static str, width: f32) -> Div {
    div()
        .debug_selector(move || selector.into())
        .w(px(width))
        .h(px(32.))
}

fn at(left: f32, top: f32, child: impl gpui::IntoElement) -> AnyElement {
    div()
        .absolute()
        .left(px(left))
        .top(px(top))
        .child(child)
        .into_any_element()
}

/// 一个放在 `(300, 200)` 的 tooltip,`setup` 改它的参数。
fn single(
    setup: impl Fn(Tooltip) -> Tooltip + 'static,
) -> impl Fn(&mut Window, &mut App) -> AnyElement {
    move |_, _| {
        at(
            300.,
            200.,
            setup(Tooltip::new("tooltip").content("Save")).child(target("target", 80.)),
        )
    }
}

fn row() -> TooltipGroup {
    TooltipGroup::new("group").flex().gap(px(40.)).children(
        ["a", "b", "c"].map(|name| Tooltip::new(name).content(name).child(target(name, 60.))),
    )
}

#[gpui::test]
fn tooltip_open_delay(cx: &mut TestAppContext) {
    let cx = open(cx, single(|tooltip| tooltip));
    let center = part(cx, "target").center();
    hover(cx, center);
    frame(cx, 190);
    assert!(bubble(cx).is_none(), "未满 200ms");
    frame(cx, 20);
    assert!(bubble(cx).is_some());
}

#[gpui::test]
fn tooltip_side_offset_flip(cx: &mut TestAppContext) {
    let top = Rc::new(Cell::new(200.));
    let source = top.clone();
    let cx = open(cx, move |_, _| {
        at(
            300.,
            source.get(),
            Tooltip::new("tooltip")
                .content("Save")
                .delay_duration(Duration::ZERO)
                .child(target("target", 80.)),
        )
    });
    let trigger = part(cx, "target");
    hover(cx, trigger.center());
    settle(cx);
    let above = shown(cx);
    assert!(near(above.bottom(), trigger.top() - px(8.)));
    assert!(near(above.center().x, trigger.center().x));

    top.set(4.);
    redraw(cx);
    let trigger = part(cx, "target");
    hover(cx, trigger.center());
    settle(cx);
    assert!(near(shown(cx).top(), trigger.bottom() + px(8.)), "放不下时翻到下面");
}

#[gpui::test]
fn tooltip_height_24(cx: &mut TestAppContext) {
    let shortcut = Rc::new(Cell::new(false));
    let source = shortcut.clone();
    let cx = open(cx, move |_, _| {
        let tooltip = Tooltip::new("tooltip").content("Cut").open(true);
        let tooltip = if source.get() {
            tooltip.shortcut("mod+x")
        } else {
            tooltip
        };
        at(300., 200., tooltip.child(target("target", 80.)))
    });
    settle(cx);
    assert_eq!(shown(cx).size.height, px(24.));
    let plain = shown(cx).size.width;

    shortcut.set(true);
    redraw(cx);
    settle(cx);
    assert_eq!(shown(cx).size.height, px(24.), "键帽不撑高气泡");
    assert!(shown(cx).size.width > plain);
}

#[gpui::test]
fn tooltip_close_paths(cx: &mut TestAppContext) {
    let cx = open(cx, single(|tooltip| tooltip.delay_duration(Duration::ZERO)));
    let center = part(cx, "target").center();

    hover(cx, center);
    settle(cx);
    leave(cx);
    frame(cx, 16);
    assert!(bubble(cx).is_some(), "退场还在进行");
    settle(cx);
    assert!(bubble(cx).is_none(), "离开后卸载");

    hover(cx, center);
    settle(cx);
    cx.simulate_click(center, Modifiers::default());
    settle(cx);
    assert!(bubble(cx).is_none(), "按下关闭");
    hover(cx, center + point(px(2.), px(0.)));
    settle(cx);
    assert!(bubble(cx).is_none(), "指针不离开就不再打开");

    leave(cx);
    hover(cx, center);
    settle(cx);
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(bubble(cx).is_none(), "Escape 关闭");
}

#[gpui::test]
fn tooltip_focus_visible_opens_instantly(cx: &mut TestAppContext) {
    let focus = cx.update(|cx| cx.focus_handle());
    let source = focus.clone();
    let cx = open(cx, move |_, _| {
        at(
            300.,
            200.,
            Tooltip::new("tooltip").content("Save").child(
                div()
                    .debug_selector(|| "target".into())
                    .child(Button::new("save").text("Save").track_focus(&source)),
            ),
        )
    });
    cx.simulate_keystrokes("a");
    cx.update(|window, cx| window.focus(&focus, cx));
    cx.run_until_parked();
    redraw(cx);
    assert!(bubble(cx).is_some(), "键盘焦点不等延迟");
    cx.update(|window, cx| window.blur(cx));
    redraw(cx);
    settle(cx);
    assert!(bubble(cx).is_none(), "失焦关闭");

    let center = part(cx, "target").center();
    cx.simulate_click(center, Modifiers::default());
    leave(cx);
    settle(cx);
    assert!(bubble(cx).is_none(), "指针点击带来的焦点不打开");
}

#[gpui::test]
fn tooltip_hoverable_toggle(cx: &mut TestAppContext) {
    let hoverable = Rc::new(Cell::new(true));
    let source = hoverable.clone();
    let cx = open(cx, move |_, _| {
        at(
            300.,
            200.,
            Tooltip::new("tooltip")
                .content("Save")
                .delay_duration(Duration::ZERO)
                .hoverable(source.get())
                .child(target("target", 80.)),
        )
    });
    let trigger = part(cx, "target");
    let gap = point(trigger.center().x, trigger.top() - px(4.));

    hover(cx, trigger.center());
    settle(cx);
    hover(cx, gap);
    let over = shown(cx).center();
    hover(cx, over);
    settle(cx);
    assert!(bubble(cx).is_some(), "指针可以越过缝移到气泡上");

    leave(cx);
    settle(cx);
    hoverable.set(false);
    redraw(cx);
    hover(cx, trigger.center());
    settle(cx);
    hover(cx, gap);
    settle(cx);
    assert!(bubble(cx).is_none());
}

#[gpui::test]
fn tooltip_controlled_open(cx: &mut TestAppContext) {
    let forced = Rc::new(Cell::new(true));
    let changes = Rc::new(RefCell::new(Vec::new()));
    let cx = open(cx, {
        let (forced, changes) = (forced.clone(), changes.clone());
        move |_, _| {
            let changes = changes.clone();
            at(
                300.,
                200.,
                Tooltip::new("tooltip")
                    .content("Save")
                    .delay_duration(Duration::ZERO)
                    .open(forced.get())
                    .on_open_change(move |open, _, _| changes.borrow_mut().push(open))
                    .child(target("target", 80.)),
            )
        }
    });
    settle(cx);
    assert!(bubble(cx).is_some(), "不用悬停");

    forced.set(false);
    redraw(cx);
    settle(cx);
    let center = part(cx, "target").center();
    hover(cx, center);
    settle(cx);
    assert!(bubble(cx).is_none());
    assert_eq!(*changes.borrow(), [true], "照常报告悬停想要的状态");
}

#[gpui::test]
fn tooltip_follow_cursor_axis(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        at(
            200.,
            200.,
            Tooltip::new("tooltip")
                .content("x")
                .delay_duration(Duration::ZERO)
                .follow_cursor(Axis::Horizontal)
                .child(target("target", 300.)),
        )
    });
    let trigger = part(cx, "target");
    let y = trigger.center().y;
    hover(cx, point(trigger.left() + px(40.), y));
    settle(cx);
    let first = shown(cx);
    assert!(near(first.center().x, trigger.left() + px(40.)));

    hover(cx, point(trigger.left() + px(240.), y));
    redraw(cx);
    let moved = shown(cx);
    assert!(near(moved.center().x, trigger.left() + px(240.)), "不加缓动");
    assert_eq!(moved.top(), first.top());
}

#[gpui::test]
fn tooltip_reduced_motion(cx: &mut TestAppContext) {
    let cx = open(cx, single(|tooltip| tooltip.delay_duration(Duration::ZERO)));
    cx.update(|_, cx| ZxTheme::set_reduced_motion(Some(true), cx));
    let center = part(cx, "target").center();
    hover(cx, center);
    let first = shown(cx);
    settle(cx);
    assert_eq!(shown(cx), first, "没有位移");
}

#[gpui::test]
fn tooltip_skip_delay_window(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        at(
            200.,
            200.,
            TooltipProvider::new("provider").child(
                div().flex().gap(px(40.)).children(["a", "b"].map(|name| {
                    Tooltip::new(name).content(name).child(target(name, 60.))
                })),
            ),
        )
    });
    let (a, b) = (part(cx, "a").center(), part(cx, "b").center());
    hover(cx, a);
    frame(cx, 210);
    settle(cx);
    leave(cx);
    frame(cx, 100);
    settle_exit(cx);
    hover(cx, b);
    assert!(bubble(cx).is_some(), "窗口内的邻居不用等");

    leave(cx);
    frame(cx, 400);
    settle(cx);
    hover(cx, a);
    frame(cx, 100);
    assert!(bubble(cx).is_none(), "过了窗口重新等");
}

/// 只走完退场,不越过 300ms 的免延迟窗口。
fn settle_exit(cx: &mut VisualTestContext) {
    for _ in 0..6 {
        frame(cx, 16);
    }
}

#[gpui::test]
fn tooltip_group_glides(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| at(200., 200., row()));
    let (a, b) = (part(cx, "a").center(), part(cx, "b").center());
    hover(cx, a);
    frame(cx, 210);
    settle(cx);
    assert!(near(shown(cx).center().x, a.x));

    hover(cx, b);
    frame(cx, 16);
    frame(cx, 16);
    let midway = shown(cx).center().x;
    assert!(midway > a.x && midway < b.x, "从旧位置滑过去: {midway:?}");

    hover(cx, a);
    let turned = shown(cx).center().x;
    assert!((turned - midway).abs() < px(8.), "中途反向时位置连续");
    settle(cx);
    assert!(near(shown(cx).center().x, a.x));
}

#[gpui::test]
fn tooltip_group_sweep_single_bubble(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| at(200., 200., row()));
    let centers = ["a", "b", "c"].map(|name| part(cx, name).center());
    hover(cx, centers[0]);
    frame(cx, 210);
    for center in centers {
        hover(cx, center);
        frame(cx, 8);
    }
    settle(cx);
    assert!(near(shown(cx).center().x, centers[2].x), "停在指针所在项");
}

#[gpui::test]
fn tooltip_group_hold_150(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| at(200., 200., row()));
    let a = part(cx, "a").center();
    hover(cx, a);
    frame(cx, 210);
    settle(cx);
    let resting = shown(cx);

    leave(cx);
    frame(cx, 100);
    assert_eq!(shown(cx), resting, "保持期内原样不动");
    frame(cx, 60);
    settle(cx);
    assert!(bubble(cx).is_none());
}

#[gpui::test]
fn tooltip_group_pointer_through(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        at(
            200.,
            200.,
            TooltipGroup::new("group").flex().flex_col().children(
                ["a", "b"].map(|name| Tooltip::new(name).content(name).child(target(name, 60.))),
            ),
        )
    });
    let (a, b) = (part(cx, "a").center(), part(cx, "b").center());
    // b 的气泡盖在 a 上面,指针移到 a 时仍应当换成 a。
    hover(cx, b);
    frame(cx, 210);
    settle(cx);
    let over_a = shown(cx);
    hover(cx, a);
    settle(cx);
    assert!(shown(cx).top() < over_a.top());
}
