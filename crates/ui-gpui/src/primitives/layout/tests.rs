use std::time::Duration;

use gpui_kit::{
    self as gpui, Context, InteractiveElement as _, ParentElement as _, Render,
    StatefulInteractiveElement as _, TestAppContext, VisualTestContext, div, size,
};

use super::*;

const NAMES: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
const ROW: f32 = 40.0;

struct List {
    layout: Layout,
    order: Vec<&'static str>,
    leaving: Option<&'static str>,
    left: usize,
    top: f32,
    tall: Option<&'static str>,
    clicks: Vec<&'static str>,
}

impl Render for List {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.order.iter().copied().chain(self.leaving);
        let rows: Vec<_> = rows
            .map(|name| {
                let height = if self.tall == Some(name) { 2.0 * ROW } else { ROW };
                let row = div()
                    .id(name)
                    .debug_selector(move || name.into())
                    .w_full()
                    .h(px(height))
                    .flex_none()
                    .on_click(cx.listener(move |this, _, _, _| this.clicks.push(name)));
                let view = cx.entity().downgrade();
                layout_item(&self.layout, name, row)
                    .leaving(self.leaving == Some(name))
                    .on_left(move |_, cx| {
                        view.update(cx, |this, cx| {
                            this.left += 1;
                            this.leaving = None;
                            cx.notify();
                        })
                        .ok();
                    })
            })
            .collect();
        div().pt(px(self.top)).child(layout_group(
            &self.layout,
            &self.order,
            div().flex().flex_col().children(rows),
        ))
    }
}

struct Fixture<'a> {
    view: gpui::Entity<List>,
    cx: &'a mut VisualTestContext,
}

impl<'a> Fixture<'a> {
    fn new(cx: &'a mut TestAppContext) -> Self {
        let (view, cx) = cx.add_window_view(|_, _| List {
            layout: Layout::new(),
            order: NAMES[..4].to_vec(),
            leaving: None,
            left: 0,
            top: 0.0,
            tall: None,
            clicks: Vec::new(),
        });
        cx.run_until_parked();
        Self { view, cx }
    }

    fn change(&mut self, f: impl FnOnce(&mut List)) {
        self.view.update(self.cx, |list, cx| {
            f(list);
            cx.notify();
        });
        self.cx.run_until_parked();
    }

    fn frame(&mut self, millis: u64) {
        self.cx.executor().advance_clock(Duration::from_millis(millis));
        self.cx.update(|window, cx| window.simulate_next_frame(cx));
        self.cx.run_until_parked();
    }

    fn pending(&mut self) -> usize {
        self.cx.update(|window, cx| window.simulate_next_frame(cx))
    }

    fn y(&mut self, name: &'static str) -> f32 {
        self.cx.debug_bounds(name).expect("条目应当在画面上").top().as_f32()
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.6
}

#[gpui::test]
fn first_show_is_in_place(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    for (index, name) in NAMES[..4].iter().enumerate() {
        assert_eq!(list.y(name), index as f32 * ROW);
    }
    assert_eq!(list.pending(), 0);
}

#[gpui::test]
fn reorder_slides_from_the_old_place(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.change(|list| list.order = vec!["b", "c", "d", "a"]);
    assert_eq!(list.y("a"), 0.0, "第一帧仍画在原处");
    assert_eq!(list.y("b"), ROW);

    let mut last = 0.0;
    for _ in 0..4 {
        list.frame(16);
        let y = list.y("a");
        assert!(last < y && y < 3.0 * ROW, "应单调靠近新位置,{last} → {y}");
        last = y;
    }
    list.frame(400);
    assert_eq!(list.y("a"), 3.0 * ROW);
    assert_eq!(list.y("b"), 0.0);
    list.pending();
    list.cx.run_until_parked();
    assert_eq!(list.pending(), 0, "停稳后不再请求帧");
}

#[gpui::test]
fn turning_back_midway_keeps_position_and_velocity(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.change(|list| list.order = vec!["b", "c", "d", "a"]);
    list.frame(16);
    list.frame(16);
    let before = list.y("a");
    list.change(|list| list.order = vec!["a", "b", "c", "d"]);
    assert!(close(list.y("a"), before), "反向那一帧不跳");
    list.frame(2);
    assert!(list.y("a") > before, "保留速度:先继续往前,再折返");
    list.frame(400);
    assert_eq!(list.y("a"), 0.0);
}

#[gpui::test]
fn rapid_reorders_end_in_the_last_order(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    for order in [
        ["b", "a", "c", "d"],
        ["d", "a", "b", "c"],
        ["c", "d", "a", "b"],
        ["a", "c", "b", "d"],
        ["d", "c", "b", "a"],
    ] {
        list.change(|list| list.order = order.to_vec());
        list.frame(16);
    }
    list.frame(400);
    for (index, name) in ["d", "c", "b", "a"].into_iter().enumerate() {
        assert_eq!(list.y(name), index as f32 * ROW);
    }
}

#[gpui::test]
fn moves_that_are_not_reorders_land_at_once(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.change(|list| list.top = 100.0);
    assert_eq!(list.y("c"), 100.0 + 2.0 * ROW, "容器移动");
    list.change(|list| list.tall = Some("a"));
    assert_eq!(list.y("c"), 100.0 + 3.0 * ROW, "条目变高");
    assert_eq!(list.pending(), 0);
}

#[gpui::test]
fn moving_the_container_midway_only_shifts(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.change(|list| list.order = vec!["b", "c", "d", "a"]);
    list.frame(16);
    let before = list.y("a");
    list.change(|list| list.top = 100.0);
    assert!(close(list.y("a"), before + 100.0));
    list.frame(400);
    assert_eq!(list.y("a"), 100.0 + 3.0 * ROW);
}

#[gpui::test]
fn resizing_the_window_does_not_animate(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.cx.simulate_resize(size(px(500.0), px(700.0)));
    list.change(|_| {});
    assert_eq!(list.y("d"), 3.0 * ROW);
    assert_eq!(list.pending(), 0);
}

#[gpui::test]
fn added_item_appears_in_its_own_place(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.change(|list| list.order.insert(1, "e"));
    assert_eq!(list.y("e"), ROW, "新增项不滑入");
    assert_eq!(list.y("b"), ROW, "其余项从原处让位");
    list.frame(400);
    assert_eq!(list.y("b"), 2.0 * ROW);
}

#[gpui::test]
fn removed_item_frees_its_place_and_ignores_input(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.change(|list| {
        list.order.remove(1);
        list.leaving = Some("b");
    });
    assert_eq!(list.y("b"), ROW, "停在原处");
    assert_eq!(list.y("c"), 2.0 * ROW);
    list.frame(16);
    assert_eq!(list.y("b"), ROW);
    assert!(list.y("c") < 2.0 * ROW, "不等淡出结束就开始移动");

    let layout = list.view.read_with(list.cx, |list, _| list.layout.clone());
    assert_eq!(layout.slot("c").map(|slot| slot.top()), Some(px(ROW)));

    // 只有正在淡出的 `b` 和滑过来的 `c` 盖着这一点;`c` 已经到了才点得中。
    list.cx.simulate_click(point(px(10.0), px(ROW + 1.0)), Default::default());
    let clicks = list.view.read_with(list.cx, |list, _| list.clicks.clone());
    assert!(!clicks.contains(&"b"), "淡出中的项不接收点击");

    list.frame(100);
    list.frame(16);
    assert_eq!(list.view.read_with(list.cx, |list, _| list.left), 1);
    assert!(list.cx.debug_bounds("b").is_none());
}

#[gpui::test]
fn moving_items_are_hit_where_they_are_drawn(cx: &mut TestAppContext) {
    let mut list = Fixture::new(cx);
    list.change(|list| list.order = vec!["b", "c", "d", "a"]);
    list.frame(16);
    let y = list.y("d");
    assert!(y > 2.0 * ROW);
    list.cx.simulate_click(point(px(10.0), px(y + ROW - 2.0)), Default::default());
    let clicks = list.view.read_with(list.cx, |list, _| list.clicks.clone());
    assert_eq!(clicks, ["d"]);
}

#[gpui::test]
fn reduced_motion_lands_at_once(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
    let mut list = Fixture::new(cx);
    list.change(|list| list.order = vec!["d", "c", "b", "a"]);
    assert_eq!(list.y("a"), 3.0 * ROW);
    assert_eq!(list.y("d"), 0.0);
}

#[test]
fn reorder_needs_the_leading_edge_past_the_midpoint() {
    let ranges: Vec<_> = (0..4)
        .map(|index| (px(index as f32 * ROW), px((index + 1) as f32 * ROW)))
        .collect();
    let at = |index, offset, movement| reorder_index(&ranges, index, px(offset), px(movement));
    assert_eq!(at(1, 19.0, 1.0), 1);
    assert_eq!(at(1, 21.0, 1.0), 2);
    assert_eq!(at(1, 61.0, 1.0), 3, "快速拖动一次越过两项");
    assert_eq!(at(1, 21.0, -1.0), 1, "回头时不看前方的项");
    assert_eq!(at(1, -21.0, -1.0), 0);
    assert_eq!(at(3, 500.0, 1.0), 3);
    assert_eq!(at(1, 21.0, 0.0), 1);
}
