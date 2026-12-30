//! 开关。轨道是 `nsh_base::switch`(角色、点击、键盘);整行是指针区域,滑块可拖。
//! 手感记录见 `components/switch/craft.md`。

use nsh_base::switch as base_switch;
use nsh_core::element::{layout_rtl, request_animation_frame};
use nsh_core::prelude::*;
use nsh_core::TransformKind;

use crate::field::faded;
use crate::primitives::{Scrub, ScrubPhase, Tier, color_transition, scrub, travel};
use crate::theme::{
    RadiusStyle, Size, box_shadows, color, config, palette, reduced_motion, scope_size, sizes,
};
use crate::tokens::{FontWeight as Weight, Shadow};
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 滑块与轨道的留白。
const INSET: f32 = 2.0;
/// 移动超过它才算拖动。
const DRAG_SLOP: f32 = 2.0;
const DIMMED: f32 = 0.5;
const THUMB: u32 = 0xFFFF_FFFF;

#[derive(Debug, Clone, Copy)]
struct Metrics {
    width: f32,
    height: f32,
    /// 行的上下内边距。
    pad: f32,
    /// 按压时加宽与压扁。
    press: f32,
}

fn metrics(size: Size) -> Metrics {
    match size {
        Size::Default => Metrics {
            width: 34.0,
            height: 20.0,
            pad: 8.0,
            press: 4.0,
        },
        Size::Compact => Metrics {
            width: 28.0,
            height: 16.0,
            pad: 4.0,
            press: 3.0,
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Knob {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

/// 滑块相对轨道左上角的矩形(从左到右的布局)。
fn knob(metrics: Metrics, on: bool, hovered: bool, pressed: bool) -> Knob {
    let rest = metrics.height - INSET * 2.0;
    let (grow, squash) = if pressed {
        (metrics.press, metrics.press)
    } else if hovered {
        (2.0, 0.0)
    } else {
        (0.0, 0.0)
    };
    let width = rest + grow;
    Knob {
        x: if on {
            metrics.width - INSET - width
        } else {
            INSET
        },
        y: INSET + squash / 2.0,
        width,
        height: rest - squash,
    }
}

fn corner() -> Length {
    px(if config().radius == RadiusStyle::Sharp {
        0.0
    } else {
        9999.0
    })
    .into()
}

/// The props of [`Switch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SwitchProps {
    /// Text beside the switch, also its accessible name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Keeps the label as the accessible name without drawing it.
    #[prop(default)]
    pub hide_label: Prop<bool>,
    /// Controlled state. Pair it with onCheckedChange.
    pub checked: Prop<Option<bool>>,
    /// Initial state when uncontrolled.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Dims the row and ignores input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// 34×20 or 28×16 track. Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
}

/// The events of a [`Switch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SwitchEvent {
    /// A click, Space, Enter, or a drag released past the midpoint.
    #[args(checked)]
    CheckedChange(bool),
}

/// The pointer and keyboard state the thumb follows.
#[derive(Clone, Copy)]
struct Gesture {
    hovered: Signal<bool>,
    pressed: Signal<bool>,
    dragging: Signal<bool>,
    /// 刚拖完:同一次松手产生的点击丢弃。
    dragged: Stored<bool>,
    /// 松手速度,交给下一次归位的弹簧。
    velocity: Stored<Option<f32>>,
}

/// A switch whose whole row toggles it; the thumb can be dragged.
#[component]
pub fn Switch(props: SwitchProps, cx: Scope<SwitchEvent>) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let own = signal(props.default_checked.get_untracked());
    let checked = computed(move || props.checked.get().unwrap_or_else(|| own.get()));
    let gesture = Gesture {
        hovered: signal(false),
        pressed: signal(false),
        dragging: signal(false),
        dragged: stored(false),
        velocity: stored(None),
    };
    let toggle = move || {
        if props.disabled.get_untracked() || gesture.dragged.with(|dragged| *dragged) {
            return;
        }
        let next = !checked.get_untracked();
        if props.checked.get_untracked().is_none() {
            own.set(next);
        }
        cx.emit(SwitchEvent::CheckedChange(next));
    };

    // 滑块
    let rect = computed(move || {
        let metrics = metrics(size());
        let mut rect = knob(
            metrics,
            checked.get(),
            gesture.hovered.get() && !props.disabled.get(),
            gesture.pressed.get(),
        );
        if layout_rtl() {
            rect.x = metrics.width - rect.x - rect.width;
        }
        rect
    });
    let first = rect.get_untracked();
    let x = animated_value(first.x);
    let y = animated_value(first.y);
    let extent = signal((first.width, first.height));
    let thumb = element_ref();
    effect(move || {
        let rect = rect.get();
        let dragging = gesture.dragging.get();
        untracked(|| {
            let next = (rect.width, rect.height);
            if next != extent.get_untracked() {
                if !reduced_motion() {
                    thumb.animate_layout(Tier::Moderate.layout());
                }
                extent.set(next);
            }
            travel(&y, rect.y, Tier::Moderate);
            if dragging {
                return;
            }
            match gesture.velocity.with(Option::take) {
                Some(velocity) if !reduced_motion() => {
                    let mut spring = Tier::Moderate.spring();
                    spring.velocity = Some(velocity);
                    x.spring(rect.x, spring);
                }
                _ => travel(&x, rect.x, Tier::Moderate),
            }
        });
    });

    let origin = stored(0.0_f32);
    let drag = move |step: Scrub| {
        let metrics = metrics(untracked(size));
        let limit = metrics.width - INSET - (metrics.height - INSET * 2.0 + metrics.press);
        let at = origin.with(|origin| *origin + step.dx).clamp(INSET, limit);
        match step.phase {
            ScrubPhase::Down => {
                gesture.dragged.with(|dragged| *dragged = false);
                gesture.pressed.set(true);
                // 按下态滑块从当前目标起步
                origin.with(|origin| *origin = rect.get_untracked().x);
            }
            ScrubPhase::Move => {
                if gesture.dragging.get_untracked() || step.dx.abs() >= DRAG_SLOP {
                    gesture.dragging.set(true);
                    x.set(at);
                }
            }
            ScrubPhase::Up => {
                if gesture.dragging.get_untracked() {
                    let past = at > (INSET + limit) / 2.0;
                    let on = past != untracked(layout_rtl);
                    gesture.velocity.with(|v| *v = Some(step.velocity));
                    if on != checked.get_untracked() {
                        toggle();
                    }
                    gesture.dragged.with(|dragged| *dragged = true);
                    let dragged = gesture.dragged;
                    request_animation_frame(move |_| {
                        dragged.try_with(|dragged| *dragged = false);
                    });
                }
                gesture.pressed.set(false);
                gesture.dragging.set(false);
            }
            ScrubPhase::Cancel => {
                gesture.pressed.set(false);
                gesture.dragging.set(false);
            }
        }
    };

    let height = move || -> Length { px(metrics(size()).height).into() };
    let track = color_transition(base_switch())
        .checked(move || checked.get())
        .disabled(props.disabled)
        .accessibility_label(move || Some(props.label.get()))
        .on_change(move |_: &bool| toggle())
        .flex_shrink_0()
        .w(move || -> Length { px(metrics(size()).width).into() })
        .h(height)
        .rounded(corner)
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if checked.get() {
                palette.accent
            } else {
                palette.neutral
            })
            .into()
        })
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(2.0))
        })
        // 悬停的加深层
        .child(
            color_transition(view())
                .absolute()
                .inset(px(0.0))
                .rounded(corner)
                .pointer_events(PointerEvents::None)
                .bg(move || -> AdaptiveColor {
                    let palette = palette();
                    rgba(match (gesture.hovered.get(), checked.get()) {
                        (false, _) => 0,
                        (true, true) => 0x0000_0014,
                        (true, false) => faded(palette.overlay | 0xFF, 0.1),
                    })
                    .into()
                }),
        )
        .child(
            view()
                .element_ref(&thumb)
                .absolute()
                .left(px(0.0))
                .top(px(0.0))
                .w(move || -> Length { px(extent.get().0).into() })
                .h(move || -> Length { px(extent.get().1).into() })
                .rounded(corner)
                .bg(rgba(THUMB))
                .shadow(box_shadows(&[
                    Shadow {
                        x: 0.0,
                        y: 1.0,
                        blur: 3.0,
                        spread: 0.0,
                        color: 0x0000_001A,
                        inset: false,
                    },
                    Shadow {
                        x: 0.0,
                        y: 1.0,
                        blur: 2.0,
                        spread: -1.0,
                        color: 0x0000_001A,
                        inset: false,
                    },
                ]))
                .pointer_events(PointerEvents::None)
                .bind_transform(TransformKind::TranslateX, &x)
                .bind_transform(TransformKind::TranslateY, &y),
        );

    let row = view()
        .flex_row()
        .items_center()
        .gap(move || -> Length { px(sizes(Some(size())).gap).into() })
        .px(move || -> Length { px(sizes(Some(size())).pad_control).into() })
        .py(move || -> Length { px(metrics(size()).pad).into() })
        .cursor_pointer()
        .opacity(move || if props.disabled.get() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if props.disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .on_press(move |_: &PressEvent| toggle())
        .focusable(false)
        .on_mouse_enter(move |_: &MouseEvent| gesture.hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| gesture.hovered.set(false))
        // 按住 Space 时滑块呈按压形状;切换本身由轨道处理
        .on_key_down(move |event: &KeyEvent| {
            if &*event.key == " " && !event.repeat {
                gesture.pressed.set(true);
            }
        })
        .on_key_up(move |event: &KeyEvent| {
            if &*event.key == " " {
                gesture.pressed.set(false);
            }
        });
    scrub(row, Some(DRAG_SLOP), move || props.disabled.get_untracked(), drag)
        .child(track)
        .child(when(
            move || !props.hide_label.get(),
            move || {
                typed(text(props.label), TextRole::Body, Weight::NORMAL)
                    .min_w(px(0.0))
                    .accessibility_elements_hidden(true)
                    .text_color(move || -> AdaptiveColor {
                        let palette = palette();
                        rgba(if checked.get() {
                            palette.foreground
                        } else {
                            palette.muted_foreground
                        })
                        .into()
                    })
            },
        ))
}
