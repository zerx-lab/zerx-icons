//! `CarouselDots` 的行为:点击、受控与非受控、自动播放、进度与减少动态效果。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::LayoutDirection;
use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, IntoElement as _,
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Pixels, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div().flex().items_start().child((self.0)(window, cx))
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

/// 按 16ms 一帧走过 `millis`。
fn play(cx: &mut VisualTestContext, millis: u64) {
    for _ in 0..millis.div_ceil(16) {
        frame(cx, 16);
    }
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("部件应当在画面上")
}

fn width(cx: &mut VisualTestContext, selector: &'static str) -> f32 {
    f32::from(part(cx, selector).size.width)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = part(cx, selector).center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

type Calls = Rc<RefCell<Vec<usize>>>;

/// 4 个点,回调记进返回的列表。
fn dots(
    cx: &mut TestAppContext,
    configure: impl Fn(CarouselDots) -> CarouselDots + 'static,
) -> (&mut VisualTestContext, Calls) {
    let calls = Calls::default();
    let log = calls.clone();
    let cx = open(cx, move |_, _| {
        let log = log.clone();
        configure(CarouselDots::new("dots", 4))
            .on_value_change(move |index, _, _| log.borrow_mut().push(index))
            .into_any_element()
    });
    (cx, calls)
}

#[gpui::test]
fn carousel_dots_metrics_and_no_gap(cx: &mut TestAppContext) {
    let (cx, _) = dots(cx, |dots| dots);
    let (first, second) = (part(cx, "zx-dot-0"), part(cx, "zx-dot-1"));
    assert_eq!(first.size, gpui::size(px(36.), px(18.)));
    assert_eq!(second.size, gpui::size(px(18.), px(18.)));
    assert_eq!(first.right(), second.left(), "按钮相接,高亮不会熄灭");
    assert_eq!(width(cx, "zx-dot-fill"), 24.0, "静态时胶囊是满的");
}

#[gpui::test]
fn carousel_dots_controlled_reports_without_moving(cx: &mut TestAppContext) {
    let (cx, calls) = dots(cx, |dots| dots.value(0));
    click(cx, "zx-dot-2");
    click(cx, "zx-dot-0");
    play(cx, 300);
    assert_eq!(*calls.borrow(), [2, 0], "点当前点也回调");
    assert_eq!(width(cx, "zx-dot-track-0"), 24.0);
    assert_eq!(width(cx, "zx-dot-track-2"), 6.0);
}

#[gpui::test]
fn carousel_dots_uncontrolled_width_is_interruptible(cx: &mut TestAppContext) {
    let (cx, calls) = dots(cx, |dots| dots.default_value(1));
    assert_eq!(width(cx, "zx-dot-track-1"), 24.0, "首次渲染不播动画");
    click(cx, "zx-dot-2");
    frame(cx, 32);
    let midway = width(cx, "zx-dot-track-2");
    assert!(midway > 6.0 && midway < 24.0, "宽度在途中:{midway}");
    click(cx, "zx-dot-3");
    frame(cx, 1);
    let turned = width(cx, "zx-dot-track-2");
    assert!(turned > 6.0, "从当前值改向,不跳回:{turned}");
    play(cx, 500);
    assert_eq!(width(cx, "zx-dot-track-2"), 6.0);
    assert_eq!(width(cx, "zx-dot-track-3"), 24.0);
    assert_eq!(*calls.borrow(), [2, 3]);
}

#[gpui::test]
fn carousel_dots_autoplay_advances_once(cx: &mut TestAppContext) {
    let autoplay = CarouselAutoplay::new().duration(Duration::from_millis(200));
    let (cx, calls) = dots(cx, move |dots| dots.value(0).autoplay(autoplay));
    play(cx, 96);
    let fill = width(cx, "zx-dot-fill");
    assert!(fill > 6.0 && fill < 24.0, "胶囊随时间填充:{fill}");
    play(cx, 600);
    assert_eq!(*calls.borrow(), [1], "value 不变就不重复回调");
    assert_eq!(width(cx, "zx-dot-fill"), 24.0);
}

#[gpui::test]
fn carousel_dots_autoplay_uncontrolled_wraps_unless_not_looping(cx: &mut TestAppContext) {
    let looping = Rc::new(Cell::new(true));
    let current = looping.clone();
    let (cx, calls) = dots(cx, move |dots| {
        let autoplay = CarouselAutoplay::new()
            .duration(Duration::from_millis(100))
            .looping(current.get());
        dots.default_value(3).autoplay(autoplay)
    });
    play(cx, 160);
    assert_eq!(calls.borrow().first(), Some(&0));
    calls.borrow_mut().clear();
    looping.set(false);
    play(cx, 1000);
    assert_eq!(*calls.borrow(), [1, 2, 3], "停在最后一页");
}

#[gpui::test]
fn carousel_dots_pause_and_stall_do_not_count(cx: &mut TestAppContext) {
    let paused = Rc::new(Cell::new(false));
    let current = paused.clone();
    let (cx, calls) = dots(cx, move |dots| {
        let autoplay = CarouselAutoplay::new()
            .duration(Duration::from_millis(400))
            .paused(current.get());
        dots.value(0).autoplay(autoplay)
    });
    play(cx, 160);
    let held = width(cx, "zx-dot-fill");
    paused.set(true);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    play(cx, 800);
    assert_eq!(width(cx, "zx-dot-fill"), held);

    paused.set(false);
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    // 后台标签页回来的长帧不计时。
    frame(cx, 5000);
    assert!(calls.borrow().is_empty());
    play(cx, 400);
    assert_eq!(*calls.borrow(), [1]);
}

#[gpui::test]
fn carousel_dots_progress_overrides_clock(cx: &mut TestAppContext) {
    let autoplay = CarouselAutoplay::new().duration(Duration::from_millis(100));
    let (cx, calls) = dots(cx, move |dots| dots.autoplay(autoplay).progress(0.5));
    play(cx, 400);
    assert_eq!(width(cx, "zx-dot-fill"), 15.0);
    assert!(calls.borrow().is_empty());
}

#[gpui::test]
fn carousel_dots_reduced_motion_does_not_autoplay(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let autoplay = CarouselAutoplay::new().duration(Duration::from_millis(100));
    let (cx, calls) = dots(cx, move |dots| dots.autoplay(autoplay));
    play(cx, 400);
    assert!(calls.borrow().is_empty());
    assert_eq!(width(cx, "zx-dot-fill"), 6.0);
    click(cx, "zx-dot-2");
    assert_eq!(width(cx, "zx-dot-track-2"), 24.0, "宽度当帧到位");
}

#[gpui::test]
fn carousel_dots_keyboard_selects(cx: &mut TestAppContext) {
    let (cx, calls) = dots(cx, |dots| dots);
    cx.update(|window, cx| window.focus_next(cx));
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    cx.run_until_parked();
    assert_eq!(*calls.borrow(), [1]);
}

#[gpui::test]
fn carousel_dots_edge_values_and_rtl(cx: &mut TestAppContext) {
    let (cx, _) = dots(cx, |dots| dots.value(9));
    assert!(cx.debug_bounds("zx-dot-fill").is_none(), "超出范围没有胶囊");
    assert_eq!(width(cx, "zx-dot-track-0"), 6.0);
    cx.update(|window, cx| {
        LayoutDirection::Rtl.set_global(cx);
        window.refresh();
    });
    cx.run_until_parked();
    assert!(part(cx, "zx-dot-0").left() > part(cx, "zx-dot-3").left());
}
