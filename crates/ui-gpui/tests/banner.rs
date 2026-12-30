//! `Banner` 与 `Confirmation` 的行为:尺寸、操作区位置与顺序、进退场、开关状态。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, InteractiveElement as _, IntoElement as _,
    KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _, Pixels, Render,
    Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

struct Host {
    width: f32,
    build: Box<dyn Fn(&mut Window, &mut App) -> AnyElement>,
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .flex()
            .flex_col()
            .w(px(self.width))
            .child((self.build)(window, cx))
            .child(div().debug_selector(|| "below".into()).h(px(10.)))
    }
}

fn open(
    cx: &mut TestAppContext,
    width: f32,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host {
        width,
        build: Box::new(build),
    });
    cx.run_until_parked();
    cx
}

fn frame(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn play(cx: &mut VisualTestContext, millis: u64) {
    for _ in 0..millis.div_ceil(16) {
        frame(cx, 16);
    }
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("部件应当在画面上")
}

/// 横幅占的高度:下方内容被推到哪里。
fn occupied(cx: &mut VisualTestContext) -> f32 {
    f32::from(part(cx, "below").top())
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = part(cx, selector).center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn press_enter(cx: &mut VisualTestContext) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
    cx.run_until_parked();
}

type Log = Rc<RefCell<Vec<&'static str>>>;

fn action(log: &Log, name: &'static str, variant: ButtonVariant) -> BannerAction {
    let log = log.clone();
    BannerAction::new(name)
        .variant(variant)
        .text(name)
        .on_click(move |_, _, _| log.borrow_mut().push(name))
}

fn actions(log: &Log) -> BannerActions {
    BannerActions::new()
        .child(action(log, "Primary", ButtonVariant::Primary))
        .child(action(log, "Share", ButtonVariant::Secondary))
        .child(action(log, "Later", ButtonVariant::Ghost))
}

#[gpui::test]
fn banner_single_line_height_ignores_actions(cx: &mut TestAppContext) {
    let cx = open(cx, 600., |_, _| {
        div()
            .flex()
            .flex_col()
            .child(Banner::new("plain").child(BannerTitle::new("Title")))
            .child(
                Banner::new("full")
                    .dismissible(true)
                    .child(BannerTitle::new("Title"))
                    .child(actions(&Log::default())),
            )
            .child(
                Banner::new("compact")
                    .size(ZxSize::Compact)
                    .dismissible(true)
                    .child(BannerTitle::new("Title")),
            )
            .into_any_element()
    });
    frame(cx, 16);
    assert_eq!(part(cx, "zx-banner-plain").size.height, px(52.));
    assert_eq!(part(cx, "zx-banner-full").size.height, px(52.));
    assert_eq!(part(cx, "zx-banner-compact").size.height, px(42.));
}

fn lone(cx: &mut TestAppContext, width: f32, described: bool) -> (&mut VisualTestContext, Log) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, width, move |_, _| {
        let banner = Banner::new("a")
            .dismissible(true)
            .child(BannerTitle::new("Title"))
            .child(actions(&calls));
        if described {
            banner.child(BannerDescription::new("Description"))
        } else {
            banner
        }
        .into_any_element()
    });
    // 量到宽度后的下一帧定位。
    frame(cx, 16);
    (cx, log)
}

#[gpui::test]
fn banner_actions_move_below_when_described_or_narrow(cx: &mut TestAppContext) {
    let (cx, _) = lone(cx, 600., false);
    assert!(part(cx, "zx-banner-actions").top() < part(cx, "zx-banner-title").bottom());

    let mut narrow = cx.cx.clone();
    let (narrow, _) = lone(&mut narrow, 360., false);
    let title = part(narrow, "zx-banner-title");
    let row = part(narrow, "zx-banner-actions");
    assert!(row.top() >= title.bottom(), "窄时换到下方");
    assert_eq!(row.left(), title.left(), "与标题左对齐");

    let mut described = narrow.cx.clone();
    let (described, _) = lone(&mut described, 600., true);
    assert!(
        part(described, "zx-banner-actions").top()
            >= part(described, "zx-banner-description").bottom()
    );
}

#[gpui::test]
fn banner_tab_order_follows_writing_not_layout(cx: &mut TestAppContext) {
    let (cx, log) = lone(cx, 600., false);
    // 同行时最强的贴末端。
    let row = part(cx, "zx-banner-actions");
    let first = gpui::point(row.left() + px(4.), row.center().y);
    cx.simulate_click(first, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(log.borrow_mut().drain(..).collect::<Vec<_>>(), ["Later"]);

    cx.update(|window, cx| window.blur(cx));
    for _ in 0..3 {
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        press_enter(cx);
    }
    assert_eq!(*log.borrow(), ["Primary", "Share", "Later"]);
}

#[gpui::test]
fn banner_initial_open_no_animation_then_dismiss_unmounts(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, 500., move |_, _| {
        let (dismiss, change) = (calls.clone(), calls.clone());
        Banner::new("a")
            .dismissible(true)
            .on_dismiss(move |_, _| dismiss.borrow_mut().push("dismiss"))
            .on_open_change(move |open, _, _| {
                change.borrow_mut().push(if open { "open" } else { "close" })
            })
            .child(BannerTitle::new("Title"))
            .into_any_element()
    });
    assert_eq!(occupied(cx), 52.0, "首帧直接到位");

    click(cx, "zx-banner-dismiss-a");
    assert_eq!(*log.borrow(), ["dismiss", "close"]);
    play(cx, 80);
    let midway = occupied(cx);
    assert!(midway > 0.0 && midway < 52.0, "占位行在收起:{midway}");
    play(cx, 400);
    assert_eq!(occupied(cx), 0.0);
    assert!(cx.debug_bounds("zx-banner-a").is_none(), "退场后卸载");
}

#[gpui::test]
fn banner_controlled_interrupts_from_current_height(cx: &mut TestAppContext) {
    let shown = Rc::new(Cell::new(false));
    let current = shown.clone();
    let cx = open(cx, 500., move |_, _| {
        Banner::new("a")
            .open(current.get())
            .dismissible(true)
            .child(BannerTitle::new("Title"))
            .into_any_element()
    });
    assert_eq!(occupied(cx), 0.0);

    shown.set(true);
    redraw(cx);
    play(cx, 64);
    let opening = occupied(cx);
    assert!(opening > 0.0 && opening < 52.0, "进场中:{opening}");

    shown.set(false);
    redraw(cx);
    assert!((occupied(cx) - opening).abs() < 4.0, "从当前值收起");
    play(cx, 32);
    let closing = occupied(cx);
    shown.set(true);
    redraw(cx);
    assert!((occupied(cx) - closing).abs() < 4.0, "从当前值重新打开");
    play(cx, 800);
    assert_eq!(occupied(cx), 52.0);

    // 受控:按 ✕ 只回调,显隐由外部决定。
    click(cx, "zx-banner-dismiss-a");
    play(cx, 400);
    assert_eq!(occupied(cx), 52.0);
}

#[gpui::test]
fn banner_faded_ignores_clicks(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let shown = Rc::new(Cell::new(false));
    let current = shown.clone();
    let cx = open(cx, 600., move |_, _| {
        Banner::new("a")
            .open(current.get())
            .child(BannerTitle::new("Title"))
            .child(BannerDescription::new("Description"))
            .child(actions(&calls))
            .into_any_element()
    });
    shown.set(true);
    redraw(cx);
    play(cx, 48);
    let actions = part(cx, "zx-banner-title");
    cx.simulate_click(
        gpui::point(actions.left() + px(8.), actions.bottom() + px(36.)),
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert!(log.borrow().is_empty(), "出现中的不抢点击");
}

#[gpui::test]
fn banner_reduced_motion_snaps_row(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let shown = Rc::new(Cell::new(true));
    let current = shown.clone();
    let cx = open(cx, 500., move |_, _| {
        Banner::new("a")
            .open(current.get())
            .child(BannerTitle::new("Title"))
            .into_any_element()
    });
    shown.set(false);
    redraw(cx);
    assert_eq!(occupied(cx), 52.0, "先原地淡出");
    play(cx, 96);
    assert_eq!(occupied(cx), 0.0);
    shown.set(true);
    redraw(cx);
    // 重新挂载的首帧只量高度,下一帧就位,不经过中间值。
    frame(cx, 16);
    assert_eq!(occupied(cx), 52.0, "行直接到位");
}

#[gpui::test]
fn banner_dismiss_moves_focus_out(cx: &mut TestAppContext) {
    let log = Log::default();
    let calls = log.clone();
    let cx = open(cx, 500., move |_, _| {
        let after = calls.clone();
        div()
            .flex()
            .flex_col()
            .child(
                Banner::new("a")
                    .dismissible(true)
                    .child(BannerTitle::new("Title")),
            )
            .child(
                Button::new("after")
                    .text("After")
                    .on_click(move |_, _, _| after.borrow_mut().push("after")),
            )
            .into_any_element()
    });
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    press_enter(cx);
    play(cx, 32);
    press_enter(cx);
    assert_eq!(*log.borrow(), ["after"]);
}

#[gpui::test]
fn confirmation_answer_keeps_height(cx: &mut TestAppContext) {
    let state = Rc::new(Cell::new(ConfirmationState::Requested));
    let current = state.clone();
    let cx = open(cx, 480., move |_, _| {
        let approve = current.clone();
        Confirmation::new("a", "Run cargo build?")
            .description("Compiles the whole workspace.")
            .state(current.get())
            .on_approve(move |window, _| {
                approve.set(ConfirmationState::Approved);
                window.refresh();
            })
            .into_any_element()
    });
    let height = occupied(cx);
    let row = part(cx, "zx-banner-actions");
    cx.simulate_click(
        gpui::point(row.left() + px(8.), row.center().y),
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert_eq!(state.get(), ConfirmationState::Approved);
    play(cx, 160);
    assert_eq!(part(cx, "zx-confirmation-result").size.height, px(28.));
    assert_eq!(occupied(cx), height);
}
