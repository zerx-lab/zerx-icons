use std::time::{Duration, SystemTime};

use nsh_core::geometry::{point, px, size};
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, TouchAction, TouchPointer, windowed_root};

use super::*;
use crate::primitives::drag::{Drag, DragApi, DragAxis, DragMove, DragSnap, drag};
use crate::tokens;

const FRAME: Duration = Duration::from_micros(16_667);
const KEYS: [&str; 4] = ["a", "b", "c", "d"];

fn items_of(keys: &str) -> Vec<LayoutItem> {
    keys.chars()
        .map(|key| LayoutItem::new(key.to_string()))
        .collect()
}

#[component]
fn LayoutApp() -> impl IntoElement {
    let items = signal(items_of("abc"));
    let exits = signal(String::new());
    let report = signal(String::new());
    let tall = signal(false);
    let target = component_ref::<Layout>();
    for (key, order) in [
        ("1", "abc"),
        ("2", "cab"),
        ("3", "bca"),
        ("4", "dabc"),
    ] {
        on_key(key, move |_| items.set(items_of(order)));
    }
    on_key("l", move |_| items.update(|items| items[1].leaving = true));
    on_key("g", move |_| tall.set(true));
    on_key("p", move |_| {
        let Some(api) = target.api::<LayoutApi>() else {
            return;
        };
        let rows: Vec<_> = KEYS
            .iter()
            .filter_map(|key| Some((*key, api.values(key)?)))
            .collect();
        spawn(async move {
            let mut out = String::new();
            for (key, [x, y, opacity]) in rows {
                let (x, y, opacity) = (x.value().await, y.value().await, opacity.value().await);
                out.push_str(&format!("{key} {x} {y} {opacity};"));
            }
            report.set(out);
        });
    });
    view()
        .child(
            scroll().test_id("scroll").h(px(100.0)).child(
                view().items_center().pb(px(200.0)).child(
                    layout()
                        .items(move || items.get())
                        .render(move |key: &SharedString| {
                            let grows = **key == *"a";
                            view()
                                .test_id(&format!("row-{key}"))
                                .w(px(100.0))
                                .h(move || px(if grows && tall.get() { 70.0 } else { 40.0 }))
                        })
                        .on_exit(move |key: &SharedString| {
                            exits.update(|log| log.push_str(key));
                        })
                        .component_ref(&target),
                ),
            ),
        )
        .child(text(move || exits.get()).test_id("exits"))
        .child(text(move || report.get()).test_id("report"))
}

/// 一行画出来的样子。
#[derive(Debug, Clone, Copy)]
struct Painted {
    tx: f32,
    ty: f32,
    opacity: f32,
    /// 布局位置加位移
    top: f32,
    /// 布局位置
    slot: f32,
}

fn start(environment: Environment) -> Headless {
    let mut app = Headless::start(EngineConfig {
        environment,
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<LayoutApp>())
    })
    .unwrap();
    app.wait_for("id:row-a").unwrap();
    app
}

fn started() -> Headless {
    let mut app = start(Environment::default());
    app.pause_clock().unwrap();
    app
}

fn bounds(app: &Headless, id: &str) -> Bounds<Points> {
    app.screen()
        .layout(id)
        .unwrap()
        .unwrap_or_else(|| panic!("{id} is not on screen"))
        .bounds
}

fn row_of(app: &mut Headless, key: &str) -> Painted {
    app.press_key("p").unwrap();
    let report = app.screen().match_texts("id:report").unwrap().remove(0);
    let values: Vec<f32> = report
        .split(';')
        .map(|row| row.split(' ').collect::<Vec<_>>())
        .find(|row| row[0] == key)
        .unwrap_or_else(|| panic!("no row {key} in {report}"))[1..]
        .iter()
        .map(|value| value.parse().unwrap())
        .collect();
    let slot = bounds(app, &format!("id:row-{key}")).origin.y.0;
    Painted {
        tx: values[0],
        ty: values[1],
        opacity: values[2],
        top: slot + values[1],
        slot,
    }
}

#[track_caller]
fn close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.6,
        "expected {expected}, got {actual}"
    );
}

fn settle(app: &mut Headless) {
    app.run_for(Duration::from_secs(1)).unwrap();
}

#[test]
fn the_first_show_does_not_animate() {
    let mut app = started();
    for key in ["a", "b", "c"] {
        let row = row_of(&mut app, key);
        close(row.ty, 0.0);
        close(row.opacity, 1.0);
    }
}

#[test]
fn an_added_item_fades_in_place_and_the_others_slide_from_where_they_were() {
    let mut app = started();
    let top = row_of(&mut app, "a").top;
    app.press_key("4").unwrap();
    let added = row_of(&mut app, "d");
    close(added.ty, 0.0);
    assert!(added.opacity < 0.1, "opacity {}", added.opacity);
    let moved = row_of(&mut app, "a");
    close(moved.slot, top + 40.0);
    close(moved.top, top);
    settle(&mut app);
    close(row_of(&mut app, "d").opacity, 1.0);
    close(row_of(&mut app, "a").ty, 0.0);
}

#[test]
fn a_removed_item_frees_its_place_at_once_and_fades_where_it_was() {
    let mut app = started();
    let removed = row_of(&mut app, "b");
    let next = row_of(&mut app, "c");
    app.press_key("l").unwrap();
    let after = row_of(&mut app, "c");
    // 同一帧里布局已经让位,画面位置还没动
    close(after.slot, removed.slot);
    close(after.top, next.top);
    app.run_for(FRAME * 2).unwrap();
    let fading = row_of(&mut app, "b");
    close(fading.top, removed.top);
    assert!(
        fading.opacity > 0.0 && fading.opacity < 1.0,
        "opacity {}",
        fading.opacity
    );
    assert!(row_of(&mut app, "c").top < next.top);
    settle(&mut app);
    assert_eq!(app.screen().match_texts("id:exits").unwrap().remove(0), "b");
    close(row_of(&mut app, "c").ty, 0.0);
}

/// 临界阻尼弹簧 `t` 秒后的 `(位置, 速度)`,从 `from`、速度 `velocity` 走向 `to`。
fn spring_after(from: f32, velocity: f32, to: f32, t: f32) -> (f32, f32) {
    let omega = tokens::Spring::MODERATE.stiffness.sqrt();
    let x = from - to;
    let k = velocity + omega * x;
    let decay = (-omega * t).exp();
    (to + (x + k * t) * decay, (velocity - omega * k * t) * decay)
}

#[test]
fn a_reorder_midway_keeps_position_and_velocity() {
    let mut app = started();
    let origin = bounds(&app, "id:scroll").origin.y.0;
    app.press_key("2").unwrap();
    app.run_for(FRAME * 4).unwrap();
    let before = ["a", "b", "c"].map(|key| row_of(&mut app, key));
    app.press_key("3").unwrap();
    let at = ["a", "b", "c"].map(|key| row_of(&mut app, key));
    app.run_for(FRAME).unwrap();
    let after = ["a", "b", "c"].map(|key| row_of(&mut app, key));
    let frame = FRAME.as_secs_f32();
    // 各行在 abc、cab、bca 三种顺序里的位置
    let places = [[0.0, 40.0, 80.0], [40.0, 80.0, 0.0], [80.0, 0.0, 40.0]];
    for (i, [first, second, third]) in places.into_iter().enumerate() {
        let (position, velocity) = spring_after(first, 0.0, second, 4.0 * frame);
        close(before[i].top - origin, position);
        close(at[i].top - origin, position);
        close(
            after[i].top - origin,
            spring_after(position, velocity, third, frame).0,
        );
    }
}

#[test]
fn quick_reorders_end_in_the_last_order() {
    let mut app = started();
    for key in ["2", "3", "1", "2"] {
        app.press_key(key).unwrap();
        app.run_for(Duration::from_millis(20)).unwrap();
    }
    settle(&mut app);
    for (key, place) in [("c", 0.0), ("a", 40.0), ("b", 80.0)] {
        let row = row_of(&mut app, key);
        close(row.ty, 0.0);
        close(row.slot - bounds(&app, "id:scroll").origin.y.0, place);
    }
}

#[test]
fn resize_scroll_and_content_growth_do_not_animate() {
    let mut app = started();
    // 重排过一次,之后的位移不能沿用"在重排"的状态
    app.press_key("2").unwrap();
    settle(&mut app);
    let left = bounds(&app, "id:row-b").origin.x;
    app.set_viewport(size(px(300.0), px(600.0))).unwrap();
    assert_ne!(bounds(&app, "id:row-b").origin.x, left);
    close(row_of(&mut app, "b").tx, 0.0);

    app.scroll("id:scroll", px(30.0)).unwrap();
    close(row_of(&mut app, "b").ty, 0.0);

    let below = row_of(&mut app, "b").slot;
    app.press_key("g").unwrap();
    let grown = row_of(&mut app, "b");
    close(grown.slot, below + 30.0);
    close(grown.ty, 0.0);
}

#[test]
fn reduced_motion_moves_at_once_and_keeps_the_fades() {
    let mut app = start(Environment {
        reduce_motion: true,
        ..Environment::default()
    });
    app.pause_clock().unwrap();
    app.press_key("4").unwrap();
    for key in ["a", "b", "c", "d"] {
        close(row_of(&mut app, key).ty, 0.0);
    }
    app.run_for(FRAME).unwrap();
    let opacity = row_of(&mut app, "d").opacity;
    assert!(opacity > 0.0 && opacity < 1.0, "opacity {opacity}");
}

#[test]
fn reorder_index_switches_when_the_leading_edge_passes_the_next_middle() {
    let rows = [(0.0, 40.0), (40.0, 40.0), (80.0, 40.0)];
    assert_eq!(reorder_index(&rows, 0, 20.0, 1.0), 0);
    assert_eq!(reorder_index(&rows, 0, 21.0, 1.0), 1);
    assert_eq!(reorder_index(&rows, 0, 90.0, 1.0), 2);
    assert_eq!(reorder_index(&rows, 2, -21.0, -1.0), 1);
    // 只看移动方向的前缘:往回走时后缘越线不换位
    assert_eq!(reorder_index(&rows, 0, 21.0, -1.0), 0);
    assert_eq!(reorder_index(&rows, 1, 0.0, 0.0), 1);
}

#[component]
fn SortApp() -> impl IntoElement {
    let items = signal(items_of("abc"));
    let report = signal(String::new());
    let target = component_ref::<Layout>();
    let dragged = component_ref::<Drag>();
    let other = component_ref::<Drag>();
    on_key("p", move |_| {
        let (Some(layout), Some(drag)) = (target.api::<LayoutApi>(), dragged.api::<DragApi>())
        else {
            return;
        };
        let Some([_, row, _]) = layout.values("a") else {
            return;
        };
        let (_, offset) = drag.translate();
        spawn(async move {
            report.set(format!("{}", row.value().await + offset.value().await));
        });
    });
    view()
        .items_start()
        .child(
            layout()
                .items(move || items.get())
                .render(move |key: &SharedString| {
                    let key = key.clone();
                    drag()
                        .axis(DragAxis::Y)
                        // 偏移 0 就是当前的空位,松手后滑进去
                        .snap(DragSnap {
                            x: Vec::new(),
                            y: vec![0.0],
                        })
                        .component_ref(if *key == *"a" { &dragged } else { &other })
                        .on_move({
                            let key = key.clone();
                            move |moved: &DragMove| {
                                let Some(api) = target.api::<LayoutApi>() else {
                                    return;
                                };
                                let Some(to) =
                                    api.reorder_index(key.to_string(), moved.y, moved.dy, false)
                                else {
                                    return;
                                };
                                items.update(|items| {
                                    if let Some(from) = items.iter().position(|i| i.key == key) {
                                        let item = items.remove(from);
                                        items.insert(to as usize, item);
                                    }
                                });
                            }
                        })
                        .child(
                            view()
                                .test_id(&format!("item-{key}"))
                                .w(px(100.0))
                                .h(px(40.0)),
                        )
                })
                .component_ref(&target),
        )
        .child(text(move || report.get()).test_id("report"))
}

/// 被拖的 `a` 画出的顶端。
fn dragged_top(app: &mut Headless) -> f32 {
    app.press_key("p").unwrap();
    let offset: f32 = app.screen().match_texts("id:report").unwrap()[0]
        .parse()
        .unwrap();
    bounds(app, "id:item-a").origin.y.0 + offset
}

#[test]
fn reordering_while_dragging_keeps_the_item_under_the_pointer() {
    let mut app = Headless::start(EngineConfig {
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<SortApp>())
    })
    .unwrap();
    app.wait_for("id:item-a").unwrap();
    app.pause_clock().unwrap();
    let start = bounds(&app, "id:item-a").origin.y.0;
    let step = |app: &mut Headless, action| {
        app.touch(&[TouchPointer::new(1, vec![action])]).unwrap();
    };
    step(
        &mut app,
        TouchAction::Down {
            target: "id:item-a".into(),
            position: None,
        },
    );
    for dy in [15.0, 30.0, 45.0] {
        step(
            &mut app,
            TouchAction::Move {
                position: point(px(50.0), px(20.0 + dy)),
            },
        );
        close(dragged_top(&mut app), start + dy);
    }
    // 已经换到第二个位置,指针下的位置不变
    close(bounds(&app, "id:item-a").origin.y.0, start + 40.0);
    app.run_for(FRAME * 3).unwrap();
    close(dragged_top(&mut app), start + 45.0);

    step(&mut app, TouchAction::Up);
    settle(&mut app);
    close(dragged_top(&mut app), start + 40.0);
}
