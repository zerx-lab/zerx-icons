//! `CarouselDots`:轮播的圆点指示器,当前点拉长成胶囊,自动播放时随进度填充。
//! 手感记录见 `components/carousel-dots/craft.md`。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Button as BaseButton, LogicalStyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, FocusHandle, InteractiveElement as _, IntoElement, ParentElement as _,
    Refineable as _, RenderOnce, Role, SharedString, StatefulInteractiveElement as _,
    StyleRefinement, Styled, Window, div, px,
};
use web_time::Instant;

use crate::card::part_id;
use crate::primitives::{Group, Highlight, Tier, spring_px};
use crate::theme::{ActiveZx as _, Radius, color_alpha, focus_ring};

/// 点的直径与当前胶囊的宽度。
const DOT: f32 = 6.0;
const PILL: f32 = 24.0;
/// 一页的默认停留时间,是翻页间隔,不是过渡时长。
const DWELL: Duration = Duration::from_millis(3000);
/// 两帧间隔达到它视为卡顿(后台标签页),这一帧不计时。
const STALL: Duration = Duration::from_millis(100);

/// 自动播放:胶囊在 `duration` 内填满后翻页。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarouselAutoplay {
    duration: Duration,
    paused: bool,
    looping: bool,
}

impl Default for CarouselAutoplay {
    fn default() -> Self {
        Self::new()
    }
}

impl CarouselAutoplay {
    pub const fn new() -> Self {
        Self {
            duration: DWELL,
            paused: false,
            looping: true,
        }
    }

    /// 一页停留多久,默认 3 秒。
    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// 停在当前进度,恢复后接着走。
    pub fn paused(mut self, paused: bool) -> Self {
        self.paused = paused;
        self
    }

    /// 默认回到第一页;关掉后最后一页填满就停住。
    pub fn looping(mut self, looping: bool) -> Self {
        self.looping = looping;
        self
    }
}

type ValueChange = Rc<dyn Fn(usize, &mut Window, &mut App)>;
type Label = Rc<dyn Fn(usize) -> SharedString>;

/// 轮播指示器。
///
/// ```ignore
/// CarouselDots::new("slides", 4)
///     .autoplay(CarouselAutoplay::new())
///     .on_value_change(|index, _, _| {})
/// ```
#[derive(IntoElement)]
pub struct CarouselDots {
    id: ElementId,
    count: usize,
    value: Option<usize>,
    default_value: usize,
    on_value_change: Option<ValueChange>,
    autoplay: Option<CarouselAutoplay>,
    progress: Option<f32>,
    get_label: Option<Label>,
    style: StyleRefinement,
}

impl CarouselDots {
    pub fn new(id: impl Into<ElementId>, count: usize) -> Self {
        Self {
            id: id.into(),
            count,
            value: None,
            default_value: 0,
            on_value_change: None,
            autoplay: None,
            progress: None,
            get_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// 当前下标(受控)。超出范围时没有胶囊。
    pub fn value(mut self, value: usize) -> Self {
        self.value = Some(value);
        self
    }

    /// 非受控时的初始下标。
    pub fn default_value(mut self, value: usize) -> Self {
        self.default_value = value;
        self
    }

    /// 点击任意点(包括当前点)时传该下标;自动播放完一页时传下一页下标。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    pub fn autoplay(mut self, autoplay: impl Into<Option<CarouselAutoplay>>) -> Self {
        self.autoplay = autoplay.into();
        self
    }

    /// 外部驱动的 0..1 填充进度,优先于自动播放。
    pub fn progress(mut self, progress: impl Into<Option<f32>>) -> Self {
        self.progress = progress.into();
        self
    }

    /// 每个点的可访问名称,默认 `Go to slide N`。
    pub fn get_label<L: Into<SharedString>>(
        mut self,
        label: impl Fn(usize) -> L + 'static,
    ) -> Self {
        self.get_label = Some(Rc::new(move |index| label(index).into()));
        self
    }
}

impl Styled for CarouselDots {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

struct DotsState {
    /// 非受控时的当前下标。
    inner: usize,
    /// 计时所属的下标与是否开着自动播放;变了就从头来。
    seen: usize,
    playing: bool,
    /// 本页已走过的比例。
    elapsed: f32,
    advanced: bool,
    /// 上一帧的时刻;不在计时时清掉。
    last: Option<Instant>,
}

impl RenderOnce for CarouselDots {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            count,
            value,
            default_value,
            on_value_change,
            autoplay,
            progress,
            get_label,
            style,
        } = self;
        let state = window.use_keyed_state(part_id(&id, "zx-carousel"), cx, |_, _| DotsState {
            inner: default_value,
            seen: value.unwrap_or(default_value),
            playing: false,
            elapsed: 0.0,
            advanced: false,
            last: None,
        });
        let current = value.unwrap_or(state.read(cx).inner);
        let reduced = cx.reduce_motion();

        let running = autoplay.is_some_and(|a| !a.paused)
            && progress.is_none()
            && current < count
            && !reduced;
        let now = cx.background_executor().now();
        let (elapsed, advance) = state.update(cx, |state, _| {
            let playing = autoplay.is_some();
            if state.seen != current || (playing && !state.playing) {
                state.elapsed = 0.0;
                state.advanced = false;
                state.last = None;
            }
            state.seen = current;
            state.playing = playing;
            let mut advance = None;
            match autoplay {
                Some(autoplay) if running && !state.advanced => {
                    if let Some(last) = state.last {
                        let delta = now.saturating_duration_since(last);
                        if delta < STALL {
                            let step = delta.as_secs_f32() / autoplay.duration.as_secs_f32();
                            state.elapsed = (state.elapsed + step).min(1.0);
                        }
                    }
                    state.last = Some(now);
                    if state.elapsed >= 1.0 {
                        // `value` 变化之前不再回调。
                        state.advanced = true;
                        if autoplay.looping || current + 1 < count {
                            advance = Some((current + 1) % count);
                        }
                    }
                }
                _ => state.last = None,
            }
            (state.elapsed, advance)
        });

        let controlled = value.is_some();
        let select: ValueChange = {
            let state = state.clone();
            Rc::new(move |index, window, cx| {
                if !controlled {
                    state.update(cx, |state, cx| {
                        state.inner = index;
                        cx.notify();
                    });
                }
                if let Some(on_value_change) = &on_value_change {
                    on_value_change(index, window, cx);
                }
            })
        };
        if let Some(next) = advance {
            let select = select.clone();
            window.defer(cx, move |window, cx| select(next, window, cx));
        } else if running && !state.read(cx).advanced {
            window.request_animation_frame();
        }

        let shown = match progress {
            Some(progress) => progress.clamp(0.0, 1.0),
            None if autoplay.is_none() => 1.0,
            None if reduced => 0.0,
            None => elapsed,
        };
        let radius = px(match cx.zx().radius() {
            Radius::Sharp => 0.0,
            _ => 9999.0,
        });
        let foreground = cx.zx().colors().foreground;
        let (track, fill) = (
            color_alpha(foreground, 0.15),
            color_alpha(foreground, 0.4),
        );

        let group = Group::new(part_id(&id, "zx-carousel-group"), window, cx);
        let mut root = group
            .container()
            .flex_row_dir(cx)
            .items_center()
            .flex_none();
        root.style().refine(&style);
        // 触屏没有悬停。
        if !window.last_input_was_touch() {
            root = root.highlight(Highlight::new().radius(radius));
        }

        let dots: Vec<_> = window.with_id(id.clone(), |window| {
            (0..count)
                .map(|index| {
                    let active = index == current;
                    let target = px(if active { PILL } else { DOT });
                    let width = if reduced {
                        target
                    } else {
                        spring_px(("zx-dot-width", index), target, Tier::Moderate, window, cx)
                    };
                    let focus: FocusHandle = window
                        .use_keyed_state(("zx-dot-focus", index), cx, |_, cx| cx.focus_handle())
                        .read(cx)
                        .clone();
                    let label = match &get_label {
                        Some(get_label) => get_label(index),
                        None => format!("Go to slide {}", index + 1).into(),
                    };
                    let select = select.clone();
                    let ring = focus.is_focused(window) && window.last_input_was_keyboard();
                    let dot = BaseButton::new(("zx-dot", index))
                        .track_focus(&focus)
                        .debug_selector(move || format!("zx-dot-{index}"))
                        .relative()
                        .flex_none()
                        .p(px(6.))
                        .rounded(radius)
                        .cursor_pointer()
                        .accessibility_label(label)
                        .aria_selected(active)
                        .on_click(move |_, window, cx| select(index, window, cx))
                        .child(
                            div()
                                .debug_selector(move || format!("zx-dot-track-{index}"))
                                .relative()
                                .w(width)
                                .h(px(DOT))
                                .rounded(radius)
                                .bg(track)
                                .when(active, |track| {
                                    // 前缘始终是半圆:进度 0 时正好是一个圆点。
                                    let length = px(DOT) + (width - px(DOT)) * shown;
                                    track.child(
                                        div()
                                            .debug_selector(|| "zx-dot-fill".into())
                                            .absolute()
                                            .top_0()
                                            .inset_s(px(0.), cx)
                                            .w(length)
                                            .h_full()
                                            .rounded(radius)
                                            .bg(fill),
                                    )
                                }),
                        )
                        .when(ring, |dot| {
                            dot.child(
                                focus_ring(cx)
                                    .top(px(-1.))
                                    .bottom(px(-1.))
                                    .left(px(-1.))
                                    .right(px(-1.))
                                    .rounded(radius),
                            )
                        });
                    group.item(index, dot)
                })
                .collect()
        });

        // gpui 的语义节点要带 id。
        div()
            .id(id)
            .role(Role::Group)
            .aria_label("Slides")
            .flex()
            .child(root.children(dots))
    }
}
