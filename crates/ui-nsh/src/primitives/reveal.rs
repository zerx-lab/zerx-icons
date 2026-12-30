//! 占位行与本体分两条曲线的进退场(见 `components/banner/craft.md`「进退场」)。
//! 行按内容高度开合(连同后面的内容一起移动),本体淡入淡出并缩放;`slide` 时随行
//! 滑入滑出。退场播完才卸载,首次渲染就打开的直接到位。数值只来自 token。

use std::cell::Cell;
use std::rc::Rc;

use nsh_core::element::Animation;
use nsh_core::prelude::*;
use nsh_core::{LayoutCurve, LayoutTransition, TransformKind};

use super::motion::{Tier, fade};
use crate::theme::reduced_motion;
use crate::tokens;

/// 本体进场的起始缩放。
const FROM_SCALE: f32 = 0.4;
/// 行收到这个比例时本体已经看不见。
const SHRINK_TO: f32 = 0.6;

fn row_spring() -> Spring {
    let tokens::Curve::Spring {
        stiffness, damping, ..
    } = tokens::Timing::BANNER_OPEN.curve
    else {
        return Tier::Slow.spring();
    };
    Spring {
        stiffness,
        damping,
        mass: 1.0,
        velocity: None,
        frame_rate: None,
    }
}

fn close_curve() -> (f32, [f32; 4]) {
    let token = tokens::Timing::BANNER_CLOSE;
    let points = match token.curve {
        tokens::Curve::Bezier(points) => points,
        tokens::Curve::Spring { .. } => tokens::EASE_EXIT,
    };
    (token.duration.as_secs_f32() * 1000.0, points)
}

struct Layer {
    opacity: AnimatedValue,
    scale: AnimatedValue,
    y: AnimatedValue,
    /// 本体高度,滑动距离用。
    height: Cell<f32>,
    /// 下一次量到高度时从上方滑入。
    slide_in: Cell<bool>,
}

pub fn reveal<E: IntoElement + 'static>(
    open: impl Fn() -> bool + 'static,
    slide: impl Fn() -> bool + 'static,
    content: impl Fn() -> E + 'static,
) -> impl IntoElement {
    let row = element_ref();
    let open = computed(open);
    let initial = open.get_untracked();
    let mounted = signal(initial);
    let shown = signal(initial);
    let layer = Rc::new(Layer {
        opacity: animated_value(if initial { 1.0 } else { 0.0 }),
        scale: animated_value(1.0),
        y: animated_value(0.0),
        height: Cell::new(0.0),
        slide_in: Cell::new(false),
    });
    effect({
        let layer = layer.clone();
        move || {
            let next = open.get();
            untracked(|| {
                if next == shown.get_untracked() {
                    return;
                }
                let still = reduced_motion();
                let sliding = slide();
                if next {
                    let reopened = mounted.get_untracked();
                    if !still {
                        row.animate_layout(LayoutTransition::spring(row_spring()));
                    }
                    shown.set(true);
                    mounted.set(true);
                    if still {
                        layer.scale.set(1.0);
                        layer.y.set(0.0);
                        fade(&layer.opacity, 1.0, Tier::Fast);
                    } else if sliding {
                        layer.scale.set(1.0);
                        if reopened {
                            layer.y.spring(0.0, row_spring());
                        } else {
                            layer.slide_in.set(true);
                        }
                        layer.opacity.spring(1.0, row_spring());
                    } else if reopened {
                        // 关到一半重新打开:从当前值继续,不再等
                        layer.opacity.spring(1.0, Tier::Slow.spring());
                        layer.scale.spring(1.0, Tier::Slow.spring());
                    } else {
                        layer.scale.set(FROM_SCALE);
                        let delay = tokens::Spring::FAST.duration.as_secs_f32() * 1000.0;
                        for value in [&layer.opacity, &layer.scale] {
                            Animation::sequence([
                                Animation::delay(delay),
                                Animation::spring(value, 1.0, Tier::Slow.spring()),
                            ])
                            .start();
                        }
                    }
                } else if still {
                    let end = fade(&layer.opacity, 0.0, Tier::Fast);
                    spawn(async move {
                        // 中途重新打开时返回 false,保持挂载
                        if end.await {
                            shown.set(false);
                            mounted.set(false);
                        }
                    });
                } else {
                    let (ms, [x1, y1, x2, y2]) = close_curve();
                    let curve = Easing::Bezier(x1, y1, x2, y2);
                    row.animate_layout(LayoutTransition::new(
                        LayoutCurve::Bezier([x1, y1, x2, y2]),
                        ms,
                    ));
                    shown.set(false);
                    let end = if sliding {
                        layer.y.timing(-layer.height.get(), ms, curve);
                        layer.opacity.timing(0.0, ms, curve)
                    } else {
                        let fade_ms = ms * (1.0 - SHRINK_TO);
                        layer.scale.timing(SHRINK_TO, fade_ms, curve);
                        layer.opacity.timing(0.0, fade_ms, curve);
                        // 本体淡完行还在收,按行的时长卸载
                        layer.y.timing(0.0, ms, curve)
                    };
                    spawn(async move {
                        if end.await && !open.get_untracked() {
                            mounted.set(false);
                        }
                    });
                }
            });
        }
    });
    view()
        .element_ref(&row)
        .flex_shrink_0()
        .accessibility_elements_hidden(move || !open.get())
        .pointer_events(move || {
            if open.get() {
                PointerEvents::Auto
            } else {
                PointerEvents::None
            }
        })
        .h(move || -> Length {
            if shown.get() {
                auto().into()
            } else {
                px(0.0).into()
            }
        })
        // inline 进场不裁剪,回弹的过冲要露出来
        .style_when(move || !open.get(), |s| s.overflow_hidden())
        .child(when(mounted, move || {
            let measured = layer.clone();
            view()
                .flex_shrink_0()
                .app_class(SharedString::from("origin-top"))
                .bind_opacity(&layer.opacity)
                .bind_transform(TransformKind::Scale, &layer.scale)
                .bind_transform(TransformKind::TranslateY, &layer.y)
                .on_layout(move |bounds: &Bounds<Points>| {
                    let height = bounds.size.height.0;
                    measured.height.set(height);
                    if measured.slide_in.replace(false) {
                        measured.y.set(-height);
                        measured.y.spring(0.0, row_spring());
                    }
                })
                .child(content())
        }))
}
