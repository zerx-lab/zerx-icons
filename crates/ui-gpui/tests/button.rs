//! `Button` 的行为测试:量几何、回放输入,时间由测试时钟推进。

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::LayoutDirection;
use gpui_kit::base::test_support::{ElementSnapshot, find};
use gpui_kit::{
    self as gpui, AnyElement, App, Bounds, Context, FocusHandle, InteractiveElement as _,
    IntoElement as _, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement as _, Pixels, Render, Role, Styled as _, TestAppContext, VisualTestContext,
    Window, div, point, px,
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
    cx
}

fn frame(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
}

fn redraw(cx: &mut VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

fn element(cx: &mut VisualTestContext, id: &'static str) -> ElementSnapshot {
    cx.update(|window, _| find(window, &[], &id.into()).expect("元素应当在画面上"))
}

fn part(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).expect("部件应当在画面上")
}

fn mouse_down(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
}

fn mouse_up(cx: &mut VisualTestContext, at: gpui::Point<Pixels>) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
}

fn key_down(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse(key).unwrap(),
        is_held: false,
        prefer_character_input: false,
    });
}

fn key_up(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
}

fn inset_of(surface: Bounds<Pixels>, root: Bounds<Pixels>) -> [f32; 4] {
    [
        (surface.left() - root.left()).as_f32(),
        (surface.top() - root.top()).as_f32(),
        (root.right() - surface.right()).as_f32(),
        (root.bottom() - surface.bottom()).as_f32(),
    ]
}

/// 带点击计数和焦点句柄的单个按钮。
fn counted(
    cx: &mut TestAppContext,
    configure: impl Fn(Button) -> Button + 'static,
) -> (&mut VisualTestContext, Rc<Cell<usize>>, FocusHandle) {
    let clicks = Rc::new(Cell::new(0));
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(cx, {
        let (clicks, focus) = (clicks.clone(), focus.clone());
        move |_, _| {
            let clicks = clicks.clone();
            configure(Button::new("button").text("Save").track_focus(&focus))
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                .into_any_element()
        }
    });
    (cx, clicks, focus)
}

#[gpui::test]
fn button_size_and_variant_metrics(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .flex()
            .flex_col()
            .items_start()
            .child(Button::new("default").text("Save"))
            .child(Button::new("compact").text("Save").size(ButtonSize::Compact))
            .child(Button::new("icon").size(ButtonSize::Icon).label("Add"))
            .child(
                Button::new("icon-compact")
                    .size(ButtonSize::IconCompact)
                    .label("Add"),
            )
            .child(
                scoped(Button::new("scoped").text("Save").variant(ButtonVariant::Ghost))
                    .size(ZxSize::Compact),
            )
            .into_any_element()
    });
    let size = |cx: &mut VisualTestContext, id| element(cx, id).bounds().size;
    assert_eq!(size(cx, "default").height, px(36.));
    assert_eq!(size(cx, "compact").height, px(28.));
    assert_eq!(size(cx, "scoped").height, px(28.), "不传 size 时跟随区域");
    assert_eq!(size(cx, "icon"), gpui::size(px(36.), px(36.)));
    assert_eq!(size(cx, "icon-compact"), gpui::size(px(28.), px(28.)));
}

#[gpui::test]
fn button_icon_side_padding(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Button::new("button")
            .text("Add item")
            .leading_icon(Glyph::Plus)
            .into_any_element()
    });
    let root = element(cx, "button").bounds();
    let icon = part(cx, "zx-button-leading-icon");
    let label = part(cx, "zx-button-label");
    assert_eq!(icon.size.width, px(16.));
    assert_eq!(icon.left() - root.left(), px(12.), "图标一侧少 4px");
    assert_eq!(label.left() - icon.right(), px(6.));
    assert_eq!(root.right() - label.right(), px(16.));
}

#[gpui::test]
fn button_rtl_mirrors_padding(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Button::new("button")
            .text("Add item")
            .leading_icon(Glyph::Plus)
            .into_any_element()
    });
    cx.update(|_, cx| LayoutDirection::Rtl.set_global(cx));
    cx.run_until_parked();
    let root = element(cx, "button").bounds();
    let icon = part(cx, "zx-button-leading-icon");
    let label = part(cx, "zx-button-label");
    assert_eq!(root.right() - icon.right(), px(12.));
    assert_eq!(label.left() - root.left(), px(16.));
}

#[gpui::test]
fn button_shortcut_caps_and_a11y_name(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Button::new("button")
            .text("Insert")
            .shortcut("⌘↵")
            .into_any_element()
    });
    let root = element(cx, "button");
    assert_eq!(root.label(), Some("Insert"), "可访问名只含文字");
    let command = part(cx, "zx-kbd-⌘");
    let enter = part(cx, "zx-kbd-↵");
    assert_eq!(enter.left() - command.right(), px(2.));
    assert_eq!(root.bounds().right() - enter.right(), px(12.), "键帽占尾部图标的位置");
    let announced = cx.update(|window, _| find(window, &[], &"⌘".into()).is_some());
    assert!(!announced, "键帽不单独读出");
}

#[gpui::test]
fn button_shortcut_notation_draws_platform_caps(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Button::new("button")
            .text("Actions")
            .shortcut("mod+k")
            .into_any_element()
    });
    let mac = cx.update(|_, cx| is_mac_platform(cx));
    let modifier = if mac { "zx-kbd-⌘" } else { "zx-kbd-Ctrl" };
    assert!(cx.debug_bounds(modifier).is_some(), "mod 按平台画");
    assert!(cx.debug_bounds("zx-kbd-K").is_some(), "主键大写");
    assert!(cx.debug_bounds("zx-kbd-mod").is_none());
}

#[gpui::test]
fn button_icon_size_shows_leading_icon(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Button::new("button")
            .size(ButtonSize::Icon)
            .label("Add")
            .leading_icon(Glyph::Plus)
            .into_any_element()
    });
    let icon = part(cx, "zx-button-leading-icon");
    let root = element(cx, "button").bounds();
    assert_eq!(icon.center(), root.center(), "图标居中");
}

#[gpui::test]
fn button_label_nowrap_and_full_width(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        div()
            .w(px(100.))
            .flex()
            .flex_col()
            .items_start()
            .child(
                Button::new("long")
                    .text("A label that is much longer than its hundred pixel container"),
            )
            .child(div().w(px(400.)).flex().flex_col().child(
                Button::new("full").text("Save").w_full(),
            ))
            .into_any_element()
    });
    let long = element(cx, "long").bounds();
    assert!(long.size.width > px(100.), "文字不换行、不挤压");
    assert_eq!(long.size.height, px(36.));
    let full = element(cx, "full").bounds();
    assert_eq!(full.size.width, px(400.));
    let label = part(cx, "zx-button-label");
    assert!((label.center().x - full.center().x).abs() <= px(0.5));
}

fn press_geometry(cx: &mut TestAppContext, variant: ButtonVariant) {
    let cx = open(cx, move |_, _| {
        Button::new("button")
            .variant(variant)
            .text("Save")
            .w(px(400.))
            .into_any_element()
    });
    let root = element(cx, "button").bounds();
    assert_eq!(inset_of(part(cx, "zx-button-surface"), root), [0.; 4]);
    mouse_down(cx, root.center());
    cx.run_until_parked();
    frame(cx, 80);
    assert_eq!(
        inset_of(part(cx, "zx-button-surface"), root),
        [1.; 4],
        "任何宽度都是四边各 1px"
    );
    assert_eq!(element(cx, "button").bounds(), root, "命中区域不变");
    mouse_up(cx, root.center());
    cx.run_until_parked();
    frame(cx, 180);
    assert_eq!(inset_of(part(cx, "zx-button-surface"), root), [0.; 4]);
}

#[gpui::test]
fn button_press_shrinks_surface_1px_each_side(cx: &mut TestAppContext) {
    press_geometry(cx, ButtonVariant::Primary);
}

#[gpui::test]
fn button_tertiary_ring_moves_inward(cx: &mut TestAppContext) {
    press_geometry(cx, ButtonVariant::Tertiary);
}

/// 记录 `Press` 给出的内缩值,避开像素取整。
fn press_probe(cx: &mut TestAppContext) -> (&mut VisualTestContext, Rc<Cell<f32>>) {
    let inset = Rc::new(Cell::new(-1.0));
    let cx = open(cx, {
        let inset = inset.clone();
        move |_, _| {
            let inset = inset.clone();
            press("probe", move |pressed| {
                inset.set(pressed.inset.as_f32());
                div()
                    .debug_selector(|| "probe".into())
                    .w(px(400.))
                    .h(px(36.))
            })
            .into_any_element()
        }
    });
    (cx, inset)
}

#[gpui::test]
fn button_press_release_timing(cx: &mut TestAppContext) {
    let (cx, inset) = press_probe(cx);
    let center = part(cx, "probe").center();
    mouse_down(cx, center);
    cx.run_until_parked();
    frame(cx, 40);
    assert!(inset.get() > 0.0 && inset.get() < 1.0, "按下用 80ms");
    frame(cx, 40);
    assert_eq!(inset.get(), 1.0);
    mouse_up(cx, center);
    cx.run_until_parked();
    frame(cx, 80);
    assert!(inset.get() > 0.0, "松开比按下慢");
    frame(cx, 100);
    assert_eq!(inset.get(), 0.0);
}

#[gpui::test]
fn button_rapid_press_interruptible(cx: &mut TestAppContext) {
    let (cx, inset) = press_probe(cx);
    let center = part(cx, "probe").center();
    mouse_down(cx, center);
    cx.run_until_parked();
    frame(cx, 80);
    mouse_up(cx, center);
    cx.run_until_parked();
    frame(cx, 30);
    let midway = inset.get();
    assert!(midway > 0.0 && midway < 1.0);
    mouse_down(cx, center);
    cx.run_until_parked();
    assert!((inset.get() - midway).abs() < 0.05, "从当前值继续,不跳变");
    frame(cx, 80);
    assert_eq!(inset.get(), 1.0);
}

#[gpui::test]
fn button_reduced_motion_snaps_press(cx: &mut TestAppContext) {
    let (cx, inset) = press_probe(cx);
    cx.update(|_, cx| ZxTheme::set_reduced_motion(Some(true), cx));
    cx.run_until_parked();
    let center = part(cx, "probe").center();
    mouse_down(cx, center);
    cx.run_until_parked();
    assert_eq!(inset.get(), 1.0);
    mouse_up(cx, center);
    cx.run_until_parked();
    assert_eq!(inset.get(), 0.0);
}

#[gpui::test]
fn button_release_outside_no_click(cx: &mut TestAppContext) {
    let (cx, clicks, _) = counted(cx, |button| button);
    let root = element(cx, "button").bounds();
    let outside = point(root.right() + px(100.), root.center().y);
    mouse_down(cx, root.center());
    cx.simulate_mouse_move(outside, Some(MouseButton::Left), Modifiers::default());
    cx.run_until_parked();
    frame(cx, 180);
    assert_eq!(
        inset_of(part(cx, "zx-button-surface"), root),
        [0.; 4],
        "移出即复位"
    );
    mouse_up(cx, outside);
    assert_eq!(clicks.get(), 0);
    cx.simulate_click(root.center(), Modifiers::default());
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn button_keyboard_press_feedback_matches_pointer(cx: &mut TestAppContext) {
    let (cx, clicks, focus) = counted(cx, |button| button);
    cx.update(|window, cx| focus.focus(window, cx));
    cx.run_until_parked();
    let root = element(cx, "button").bounds();

    key_down(cx, "enter");
    cx.run_until_parked();
    assert_eq!(clicks.get(), 1, "Enter 按下时触发");
    frame(cx, 80);
    assert_eq!(inset_of(part(cx, "zx-button-surface"), root), [1.; 4]);
    key_up(cx, "enter");
    cx.run_until_parked();
    assert_eq!(clicks.get(), 1);
    frame(cx, 180);

    key_down(cx, "space");
    cx.run_until_parked();
    assert_eq!(clicks.get(), 1, "Space 松开时触发");
    frame(cx, 80);
    assert_eq!(inset_of(part(cx, "zx-button-surface"), root), [1.; 4]);
    key_up(cx, "space");
    cx.run_until_parked();
    assert_eq!(clicks.get(), 2);
}

#[gpui::test]
fn button_pressed_state_ends_when_focus_leaves(cx: &mut TestAppContext) {
    let other = cx.update(|cx| cx.focus_handle());
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(cx, {
        let (focus, other) = (focus.clone(), other.clone());
        move |_, _| {
            let other_target = other.clone();
            div()
                .child(
                    Button::new("button")
                        .text("Open")
                        .track_focus(&focus)
                        .on_click(move |_, window, cx| other_target.focus(window, cx)),
                )
                .child(div().track_focus(&other).size(px(10.)))
                .into_any_element()
        }
    });
    cx.update(|window, cx| focus.focus(window, cx));
    cx.run_until_parked();
    let root = element(cx, "button").bounds();
    key_down(cx, "enter");
    cx.run_until_parked();
    // 松开落在别处,按钮收不到。
    key_up(cx, "enter");
    cx.run_until_parked();
    frame(cx, 180);
    assert_eq!(inset_of(part(cx, "zx-button-surface"), root), [0.; 4]);
}

#[gpui::test]
fn button_focus_ring_only_for_keyboard(cx: &mut TestAppContext) {
    let (cx, _, _) = counted(cx, |button| button);
    let root = element(cx, "button").bounds();
    cx.simulate_click(root.center(), Modifiers::default());
    cx.run_until_parked();
    assert_eq!(element(cx, "button").focused(), Some(true));
    assert!(cx.debug_bounds("zx-button-focus").is_none());
    key_down(cx, "a");
    cx.run_until_parked();
    let ring = part(cx, "zx-button-focus");
    assert_eq!(inset_of(root, ring), [1.; 4], "贴着按钮外沿的 1px");
}

#[gpui::test]
fn button_loading_keeps_width_is_busy_and_disabled(cx: &mut TestAppContext) {
    let loading = Rc::new(Cell::new(false));
    let clicks = Rc::new(Cell::new(0));
    let cx = open(cx, {
        let (loading, clicks) = (loading.clone(), clicks.clone());
        move |_, _| {
            let clicks = clicks.clone();
            Button::new("button")
                .text("Publish")
                .shortcut("⌘↵")
                .loading(loading.get())
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1))
                .into_any_element()
        }
    });
    let idle = element(cx, "button").bounds();
    loading.set(true);
    redraw(cx);
    let busy = element(cx, "button");
    assert_eq!(busy.bounds().size, idle.size);
    assert_eq!(busy.disabled(), Some(true));
    assert_eq!(part(cx, "zx-button-spinner").size, idle.size, "spinner 铺满并居中");
    cx.simulate_click(idle.center(), Modifiers::default());
    assert_eq!(clicks.get(), 0);
    loading.set(false);
    redraw(cx);
    cx.simulate_click(idle.center(), Modifiers::default());
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn button_disabled_not_focusable(cx: &mut TestAppContext) {
    let (cx, clicks, focus) = counted(cx, |button| button.disabled(true));
    cx.update(|window, cx| window.focus_next(cx));
    cx.run_until_parked();
    assert!(!cx.update(|window, _| focus.is_focused(window)));
    let root = element(cx, "button").bounds();
    cx.simulate_click(root.center(), Modifiers::default());
    assert_eq!(clicks.get(), 0);
    mouse_down(cx, root.center());
    cx.run_until_parked();
    assert_eq!(inset_of(part(cx, "zx-button-surface"), root), [0.; 4]);
}

#[gpui::test]
fn button_held_keeps_resting_size_and_reports_expanded(cx: &mut TestAppContext) {
    let cx = open(cx, |_, _| {
        Button::new("button")
            .text("Options")
            .expanded(true)
            .into_any_element()
    });
    let root = element(cx, "button");
    assert_eq!(root.expanded(), Some(true));
    assert_eq!(inset_of(part(cx, "zx-button-surface"), root.bounds()), [0.; 4]);
}

#[gpui::test]
fn button_element_semantics(cx: &mut TestAppContext) {
    let clicks = Rc::new(RefCell::new(0));
    let focus = cx.update(|cx| cx.focus_handle());
    let cx = open(cx, {
        let (clicks, focus) = (clicks.clone(), focus.clone());
        move |_, _| {
            let clicks = clicks.clone();
            div()
                .child(Button::new("button").text("Save"))
                .child(
                    Button::new("link")
                        .text("Docs")
                        .href("https://example.com/docs")
                        .track_focus(&focus)
                        .on_click(move |_, _, _| *clicks.borrow_mut() += 1),
                )
                .into_any_element()
        }
    });
    assert_eq!(element(cx, "button").role(), Some(Role::Button));
    assert_eq!(element(cx, "link").role(), Some(Role::Link));

    cx.update(|window, cx| focus.focus(window, cx));
    cx.run_until_parked();
    key_down(cx, "space");
    key_up(cx, "space");
    cx.run_until_parked();
    assert_eq!(*clicks.borrow(), 0, "链接不响应 Space");
    assert_eq!(cx.opened_url(), None);
    key_down(cx, "enter");
    key_up(cx, "enter");
    cx.run_until_parked();
    assert_eq!(*clicks.borrow(), 1);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com/docs"));
}
