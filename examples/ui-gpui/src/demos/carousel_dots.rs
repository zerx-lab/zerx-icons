use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "carousel-dots",
    demos: &[
        ("static", r#static),
        ("autoplay", autoplay),
        ("playground", playground),
    ],
};

const PAGES: [&str; 4] = ["Home", "Search", "Library", "Settings"];
/// 换页时页名的水平位移。
const SHIFT: f32 = 24.;

/// 当前页与换页方向:1 前进,-1 后退。
#[derive(Clone, Copy)]
struct Slide {
    index: usize,
    direction: f32,
}

fn slide_state(window: &mut Window, cx: &mut App) -> Entity<Slide> {
    window.use_keyed_state("slide", cx, |_, _| Slide {
        index: 0,
        direction: 1.,
    })
}

fn go(slide: &Entity<Slide>, index: usize, direction: f32, cx: &mut App) {
    slide.update(cx, |slide, cx| {
        *slide = Slide { index, direction };
        cx.notify();
    });
}

/// 160×160 的幻灯片框。换页时新旧页名同时过渡;减少动态效果时只淡入淡出。
fn slides(names: &[SharedString], slide: Slide, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let pages: Vec<AnyElement> = names
        .iter()
        .enumerate()
        .map(|(at, name)| {
            let active = at == slide.index;
            // 首次渲染直接到位。
            let state = window.use_keyed_state(("page", at), cx, |_, cx| {
                Reveal::new(active, Tier::Moderate, cx)
            });
            let progress = state.update(cx, |reveal, cx| reveal.tick(active, window, cx));
            let shift = if cx.reduce_motion() {
                0.
            } else {
                let side = if active { 1. } else { -1. };
                side * SHIFT * slide.direction * (1. - progress)
            };
            let label = div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .opacity(progress.clamp(0., 1.))
                .child(name.clone());
            div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .child(translate(label, point(px(shift), px(0.))))
                .into_any_element()
        })
        .collect();

    let colors = cx.zx().colors();
    div()
        .id("slides")
        .relative()
        .flex_none()
        .size(px(160.))
        .overflow_hidden()
        .border_1()
        .border_color(color_alpha(colors.border, 0.6))
        .rounded(px(cx.zx().radii().container))
        .bg(color(colors.background))
        .zx_text(TextRole::Title, resolve_size(None, cx))
        .text_color(color(colors.foreground))
        .children(pages)
}

fn carousel(slides: impl IntoElement, dots: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.))
        .child(slides)
        .child(dots)
        .into_any_element()
}

fn names() -> [SharedString; 4] {
    PAGES.map(SharedString::from)
}

pub fn r#static(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = slide_state(window, cx);
    let slide = *state.read(cx);
    let pages = slides(&names(), slide, window, cx);

    carousel(
        pages,
        CarouselDots::new("dots", PAGES.len())
            .value(slide.index)
            .get_label(|at| format!("Show {}", PAGES[at]))
            .on_value_change(move |next, _, cx| {
                let direction = if next < slide.index { -1. } else { 1. };
                go(&state, next, direction, cx);
            }),
    )
}

/// 点击(指针或键盘)落在点上时记一笔:自动播放从末页回到首页仍算前进,只有点了前面的点才后退。
fn clickable(dots: CarouselDots, clicked: &Rc<Cell<bool>>) -> Div {
    let (pointer, key) = (clicked.clone(), clicked.clone());
    div()
        .capture_any_mouse_down(move |_, _, _| pointer.set(true))
        .capture_key_down(move |_, _, _| key.set(true))
        .child(dots)
}

fn advance(slide: &Entity<Slide>, next: usize, clicked: &Cell<bool>, cx: &mut App) {
    let back = clicked.take() && next < slide.read(cx).index;
    go(slide, next, if back { -1. } else { 1. }, cx);
}

pub fn autoplay(_: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = slide_state(window, cx);
    let paused = window.use_keyed_state("paused", cx, |_, _| false);
    let clicked = window
        .use_keyed_state("clicked", cx, |_, _| Rc::new(Cell::new(false)))
        .read(cx)
        .clone();
    let slide = *state.read(cx);
    let hovering = paused.clone();
    let pages = slides(&names(), slide, window, cx).on_hover(move |&hovered, _, cx| {
        hovering.update(cx, |paused, cx| {
            *paused = hovered;
            cx.notify();
        })
    });
    let flag = clicked.clone();
    let dots = CarouselDots::new("dots", PAGES.len())
        .value(slide.index)
        .autoplay(CarouselAutoplay::new().paused(*paused.read(cx)))
        .get_label(|at| format!("Show {}", PAGES[at]))
        .on_value_change(move |next, _, cx| advance(&state, next, &flag, cx));

    carousel(pages, clickable(dots, &clicked))
}

pub fn playground(props: Value, window: &mut Window, cx: &mut App) -> AnyElement {
    let state = slide_state(window, cx);
    let clicked = window
        .use_keyed_state("clicked", cx, |_, _| Rc::new(Cell::new(false)))
        .read(cx)
        .clone();
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let total = props["count"].as_f64().unwrap_or(4.).max(0.) as usize;
    let mut slide = *state.read(cx);
    slide.index = slide.index.min(total.saturating_sub(1));
    let names: Vec<SharedString> = (0..total)
        .map(|at| match PAGES.get(at) {
            Some(&page) => page.into(),
            None => format!("Slide {}", at + 1).into(),
        })
        .collect();
    let pages = slides(&names, slide, window, cx);

    let autoplay = flag("autoplay", false).then(|| {
        CarouselAutoplay::new()
            .duration(Duration::from_millis(
                props["duration"].as_f64().unwrap_or(3000.).max(1.) as u64,
            ))
            .paused(flag("paused", false))
            .looping(flag("loop", true))
    });
    let progress = flag("manualProgress", false)
        .then(|| props["progress"].as_f64().unwrap_or(0.5) as f32);
    let changed = clicked.clone();
    let dots = CarouselDots::new("dots", total)
        .value(slide.index)
        .autoplay(autoplay)
        .progress(progress)
        .get_label(move |at| format!("Show {}", names[at]))
        .on_value_change(move |next, _, cx| advance(&state, next, &changed, cx));

    carousel(pages, clickable(dots, &clicked))
}
