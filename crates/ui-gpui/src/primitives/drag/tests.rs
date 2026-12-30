use gpui_kit::{
    self as gpui, Context, InteractiveElement as _, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, TestAppContext, VisualTestContext, div,
};

use super::super::layout::{Layout, layout_group, layout_item};
use super::*;

#[derive(Clone, Debug, PartialEq)]
enum Seen {
    Release(f32),
    Cancel,
    Tap,
    Click,
}

struct Thumb {
    drag: Drag,
    bounds: Option<RangeInclusive<Pixels>>,
    snap: Vec<f32>,
    seen: Vec<Seen>,
}

impl Render for Thumb {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let see = move |seen: Seen, cx: &mut App| {
            view.update(cx, |this, _| this.seen.push(seen)).ok();
        };
        let (release, cancel, tap, click) = (see.clone(), see.clone(), see.clone(), see);
        let thumb = div()
            .id("thumb")
            .debug_selector(|| "thumb".into())
            .size(px(40.0))
            .on_click(move |_, _, cx| click(Seen::Click, cx));
        let mut area = drag_area(&self.drag, thumb)
            .axis(DragAxis::X)
            .snap_x(self.snap.iter().copied().map(px))
            .on_release(move |target, _, cx| release(Seen::Release(target.x.as_f32()), cx))
            .on_cancel(move |_, cx| cancel(Seen::Cancel, cx))
            .on_tap(move |_, cx| tap(Seen::Tap, cx));
        if let Some(bounds) = self.bounds.clone() {
            area = area.bounds_x(bounds);
        }
        div().flex().size_full().child(area)
    }
}

struct Fixture<'a> {
    view: gpui::Entity<Thumb>,
    cx: &'a mut VisualTestContext,
}

impl<'a> Fixture<'a> {
    fn new(cx: &'a mut TestAppContext, bounds: Option<(f32, f32)>, snap: &[f32]) -> Self {
        let (view, cx) = cx.add_window_view(|window, cx| {
            window.activate_window();
            Thumb {
                drag: Drag::new(Tier::Moderate, cx),
                bounds: bounds.map(|(min, max)| px(min)..=px(max)),
                snap: snap.to_vec(),
                seen: Vec::new(),
            }
        });
        cx.run_until_parked();
        Self { view, cx }
    }

    fn down(&mut self, x: f32) {
        let at = point(px(x), px(20.0));
        self.cx.simulate_mouse_down(at, MouseButton::Left, Default::default());
    }

    fn to(&mut self, x: f32) {
        let at = point(px(x), px(20.0));
        self.cx.simulate_mouse_move(at, MouseButton::Left, Default::default());
    }

    fn up(&mut self, x: f32) {
        let at = point(px(x), px(20.0));
        self.cx.simulate_mouse_up(at, MouseButton::Left, Default::default());
    }

    fn wait(&mut self, millis: u64) {
        self.cx.executor().advance_clock(Duration::from_millis(millis));
    }

    fn frame(&mut self, millis: u64) {
        self.wait(millis);
        self.cx.update(|window, cx| window.simulate_next_frame(cx));
        self.cx.run_until_parked();
    }

    /// 从 20 处按下,以恒定速度(px/ms)拖 `steps` 步,每步 8ms。返回指针最后的位置。
    fn throw(&mut self, speed: f32, steps: u32) -> f32 {
        self.down(20.0);
        let mut x = 20.0;
        for _ in 0..steps {
            self.wait(8);
            x += speed * 8.0;
            self.to(x);
        }
        x
    }

    fn x(&mut self) -> f32 {
        self.cx.debug_bounds("thumb").expect("滑块应当在画面上").left().as_f32()
    }

    fn seen(&mut self) -> Vec<Seen> {
        self.view.read_with(self.cx, |thumb, _| thumb.seen.clone())
    }
}

fn close(a: f32, b: f32, tolerance: f32) -> bool {
    (a - b).abs() <= tolerance
}

#[gpui::test]
fn below_the_start_distance_it_is_still_a_click(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[]);
    thumb.down(20.0);
    thumb.to(23.0);
    assert_eq!(thumb.x(), 0.0);
    thumb.up(23.0);
    assert_eq!(thumb.seen(), [Seen::Tap, Seen::Click]);
}

#[gpui::test]
fn past_the_start_distance_it_tracks_and_does_not_click(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[]);
    thumb.down(20.0);
    thumb.to(24.0);
    assert_eq!(thumb.x(), 4.0, "补上已走的距离");
    thumb.to(77.0);
    assert_eq!(thumb.x(), 57.0);
    thumb.wait(100);
    thumb.up(77.0);
    assert_eq!(thumb.seen(), [Seen::Release(57.0)]);
    thumb.frame(16);
    assert_eq!(thumb.x(), 57.0);
}

#[gpui::test]
fn a_throw_picks_the_stop_nearest_to_its_landing(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[0.0, 200.0, 400.0]);
    let x = thumb.throw(0.5, 10);
    assert_eq!(x, 60.0);
    thumb.up(x);
    // 松手处离 0 最近,按 500px/s 会滑到约 290。
    assert_eq!(thumb.seen(), [Seen::Release(200.0)]);
    thumb.frame(600);
    assert_eq!(thumb.x(), 200.0);
}

#[gpui::test]
fn a_pause_before_release_places_instead_of_throwing(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[0.0, 200.0, 400.0]);
    let x = thumb.throw(0.5, 10);
    thumb.wait(41);
    thumb.up(x);
    assert_eq!(thumb.seen(), [Seen::Release(0.0)]);
}

#[gpui::test]
fn release_continues_with_the_pointer_velocity(cx: &mut TestAppContext) {
    for snap in [vec![], vec![0.0, 400.0]] {
        let mut app = cx.clone();
        let mut thumb = Fixture::new(&mut app, None, &snap);
        let x = thumb.throw(0.5, 10);
        thumb.up(x);
        let from = thumb.x();
        thumb.frame(1);
        let speed = thumb.x() - from;
        // 弹簧在这 1ms 里已经开始加速,所以上限放宽。
        assert!((0.45..1.2).contains(&speed), "停靠点 {snap:?}:第一毫秒走了 {speed}px");
    }
}

#[gpui::test]
fn without_stops_it_coasts_to_the_projected_landing(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[]);
    let x = thumb.throw(0.5, 10);
    thumb.up(x);
    let [Seen::Release(target)] = thumb.seen()[..] else {
        panic!("应当只有一次松手");
    };
    assert!(close(target, 40.0 + 0.5 * 499.5, 2.0), "滑到 {target}");
    thumb.frame(100);
    assert!(thumb.x() < target);
    thumb.frame(6000);
    assert!(close(thumb.x(), target, 0.5));
}

#[gpui::test]
fn past_the_bounds_it_resists_then_returns(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, Some((0.0, 100.0)), &[]);
    thumb.down(20.0);
    thumb.to(220.0);
    let expected = 100.0 + (1.0 - 1.0 / (0.55 * 100.0 / 100.0 + 1.0)) * 100.0;
    assert!(close(thumb.x(), expected, 0.6), "{} ≠ {expected}", thumb.x());
    thumb.wait(100);
    thumb.up(220.0);
    assert_eq!(thumb.seen(), [Seen::Release(100.0)]);
    thumb.frame(600);
    assert_eq!(thumb.x(), 100.0);
}

#[gpui::test]
fn grabbing_midway_does_not_jump(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[0.0, 200.0, 400.0]);
    let x = thumb.throw(0.5, 10);
    thumb.up(x);
    thumb.frame(16);
    let before = thumb.x();
    assert!(before > 40.0 && before < 200.0);

    thumb.down(before + 10.0);
    thumb.frame(16);
    assert!(close(thumb.x(), before, 0.6), "按住就停");
    thumb.to(before + 15.0);
    assert!(close(thumb.x(), before + 5.0, 0.6), "抓取点仍在指针下");
}

#[gpui::test]
fn catching_midway_and_letting_go_is_a_release_not_a_click(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[0.0, 200.0, 400.0]);
    let x = thumb.throw(0.5, 10);
    thumb.up(x);
    thumb.frame(8);
    let caught = thumb.x();
    assert!(caught > 40.0 && caught < 100.0, "停在 {caught}");
    thumb.down(caught + 10.0);
    thumb.up(caught + 10.0);
    assert_eq!(thumb.seen(), [Seen::Release(200.0), Seen::Release(0.0)]);
    thumb.frame(600);
    assert_eq!(thumb.x(), 0.0);
}

#[gpui::test]
fn grabbing_while_out_of_bounds_does_not_jump(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, Some((0.0, 100.0)), &[]);
    thumb.down(20.0);
    thumb.to(220.0);
    thumb.wait(100);
    thumb.up(220.0);
    thumb.frame(10);
    let before = thumb.x();
    assert!(before > 100.0);
    thumb.down(before + 10.0);
    thumb.to(before + 14.0);
    assert!(thumb.x() >= before - 0.6 && thumb.x() < before + 4.0);
}

#[gpui::test]
fn escape_returns_to_the_start(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[0.0, 200.0]);
    thumb.down(20.0);
    thumb.to(180.0);
    thumb.cx.simulate_keystrokes("escape");
    assert_eq!(thumb.seen(), [Seen::Cancel]);
    thumb.up(180.0);
    assert!(!thumb.seen().iter().any(|seen| matches!(seen, Seen::Release(_))));
    thumb.frame(600);
    assert_eq!(thumb.x(), 0.0);
}

#[gpui::test]
fn losing_the_window_cancels(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[]);
    thumb.down(20.0);
    thumb.to(80.0);
    thumb.cx.deactivate_window();
    thumb.frame(16);
    assert_eq!(thumb.seen(), [Seen::Cancel]);
    thumb.frame(600);
    assert_eq!(thumb.x(), 0.0);
}

#[gpui::test]
fn reduced_motion_still_tracks_and_lands_at_once(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut thumb = Fixture::new(cx, None, &[0.0, 200.0]);
    let x = thumb.throw(0.5, 10);
    assert_eq!(thumb.x(), 40.0);
    thumb.up(x);
    assert_eq!(thumb.x(), 200.0);
}

#[gpui::test]
fn touch_starts_at_eight_pixels_and_reports_taps(cx: &mut TestAppContext) {
    let mut thumb = Fixture::new(cx, None, &[]);
    let start = point(px(20.0), px(20.0));
    let touch = |phase, x: f32| gpui::TouchEvent {
        phase,
        position: point(px(x), px(20.0)),
        ..Default::default()
    };
    thumb.cx.simulate_event(touch(TouchPhase::Started, 20.0));
    thumb.cx.simulate_event(touch(TouchPhase::Moved, 27.0));
    assert_eq!(thumb.x(), 0.0);
    thumb.cx.simulate_event(touch(TouchPhase::Ended, 27.0));
    assert_eq!(thumb.seen(), [Seen::Tap]);

    thumb.cx.simulate_event(touch(TouchPhase::Started, start.x.as_f32()));
    thumb.cx.simulate_event(touch(TouchPhase::Moved, 28.0));
    assert_eq!(thumb.x(), 8.0);
    thumb.cx.simulate_event(touch(TouchPhase::Cancelled, 28.0));
    assert_eq!(thumb.seen(), [Seen::Tap, Seen::Cancel]);
}

struct Sortable {
    layout: Layout,
    drag: Drag,
    order: Vec<&'static str>,
    held: &'static str,
}

impl Render for Sortable {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows: Vec<_> = self
            .order
            .iter()
            .map(|&name| {
                let row = div().debug_selector(move || name.into()).w(px(100.0)).h(px(40.0));
                let held = name == self.held;
                let content = if held {
                    drag_area(&self.drag, row)
                        .axis(DragAxis::Y)
                        .raised(true)
                        .snap_y([px(0.0)])
                        .on_move(cx.processor(|this, change: DragMove, _, cx| {
                            let index = this.order.iter().position(|name| *name == this.held);
                            let Some(from) = index else { return };
                            let to = this.layout.reorder(
                                &this.order,
                                from,
                                gpui::Axis::Vertical,
                                change.offset.y,
                                change.movement.y,
                            );
                            let name = this.order.remove(from);
                            this.order.insert(to, name);
                            cx.notify();
                        }))
                        .into_any_element()
                } else {
                    row.into_any_element()
                };
                layout_item(&self.layout, name, div().flex_none().child(content)).held(held)
            })
            .collect();
        div().flex().size_full().child(layout_group(
            &self.layout,
            &self.order,
            div().flex().flex_col().children(rows),
        ))
    }
}

#[gpui::test]
fn sorting_keeps_the_item_under_the_pointer(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Sortable {
        layout: Layout::new(),
        drag: Drag::new(Tier::Moderate, cx),
        order: vec!["a", "b", "c", "d"],
        held: "a",
    });
    cx.run_until_parked();
    let at = |y: f32| point(px(50.0), px(y));
    let top = |cx: &mut VisualTestContext, name| {
        cx.debug_bounds(name).expect("条目应当在画面上").top().as_f32()
    };

    cx.simulate_mouse_down(at(10.0), MouseButton::Left, Default::default());
    for y in (15..=95).step_by(5) {
        cx.executor().advance_clock(Duration::from_millis(8));
        cx.simulate_mouse_move(at(y as f32), MouseButton::Left, Default::default());
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
        assert!(close(top(cx, "a"), y as f32 - 10.0, 0.6), "指针在 {y} 时离开了指针");
    }
    let order = view.read_with(cx, |list, _| list.order.clone());
    assert_eq!(order, ["b", "c", "a", "d"]);
    assert!(top(cx, "b") < 40.0, "其余项让位");

    // 回头但没越过上一项的中线,不换回去。
    cx.simulate_mouse_move(at(90.0), MouseButton::Left, Default::default());
    assert_eq!(view.read_with(cx, |list, _| list.order.clone()), order);

    cx.simulate_mouse_up(at(90.0), MouseButton::Left, Default::default());
    assert!(close(top(cx, "a"), 80.0, 0.6), "松手那一帧不跳");
    cx.executor().advance_clock(Duration::from_millis(600));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    assert_eq!(top(cx, "a"), 80.0);
    assert_eq!(top(cx, "b"), 0.0);
}
