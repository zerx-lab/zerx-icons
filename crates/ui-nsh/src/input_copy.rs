//! 点整行复制。手感记录见 `components/input-copy/craft.md`。

use std::time::Duration;

use nsh_core::LiveRegion;
use nsh_core::element::{
    CanvasView, ClipboardWrite, Owner, Painter, Spawned, Style, StyleRefinement, layout_rtl,
    set_clipboard_text, set_timeout,
};
use nsh_core::canvas::{LineCap, LineJoin};
use nsh_core::prelude::*;
use nsh_core::{SvgPaint, TransformKind};

use crate::button::ButtonSlot;
use crate::field::faded;
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph_with, stroke_scope};
use crate::primitives::{Tier, color_transition, fade, leave, travel};
use crate::theme::{Size, color, palette, radius, reduced_motion, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::tooltip;
use crate::typography::{MONO, TextRole, typed};

#[cfg(test)]
mod tests;

/// 复制结果停留的时间。
const RESET: Duration = Duration::from_millis(2000);
const ICON: f32 = 14.0;
/// 悬停时图标的线宽。
const HOVER_STROKE: f32 = 2.0;
const DIMMED: f32 = 0.5;
/// 勾与叉的画布:`viewBox="2 4 20 16"` 缩进 14px。
const MARK_SCALE: f32 = 0.7;
pub(crate) const CHECK: (&str, f32) = ("M6 12L10 16L18 8", 17.0);
pub(crate) const CROSS: (&str, f32) = ("M9 9L15 15M15 9L9 15", 8.5);

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum InputCopyVariant {
    #[default]
    Icon,
    Button,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum InputCopyAlign {
    #[default]
    Right,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Status {
    #[default]
    Idle,
    Copied,
    Error,
}

/// The props of [`InputCopy`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputCopyProps {
    /// The text shown and copied.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Optional label above the row.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// A copy icon with a tooltip, or an icon with a visible Copy label. Read once.
    #[prop(default)]
    pub variant: Prop<InputCopyVariant>,
    /// Which end of the row holds the copy action.
    #[prop(default)]
    pub align: Prop<InputCopyAlign>,
    /// Dims the component and blocks copying.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Fixes the size step. Omitted, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
}

/// The events of an [`InputCopy`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputCopyEvent {
    /// The value reached the clipboard.
    Copy,
}

#[derive(Clone, Copy)]
struct State {
    status: Signal<Status>,
    /// 最近一次结果和它的序号:序号变了,勾重新进场重画。
    stamp: Signal<(Status, u32)>,
    hovered: Signal<bool>,
    /// 强制打开或关闭提示。
    forced: Signal<Option<bool>>,
    /// 提示自己想不想开。
    wanted: Signal<bool>,
    hint: Signal<SharedString>,
    /// 按下那一刻提示是否可见。
    was_visible: Stored<bool>,
    seq: Stored<u32>,
    timer: Stored<Option<Spawned<()>>>,
}

const IDLE_HINT: &str = "Copy to clipboard";

fn copy(state: State, owner: Owner, value: SharedString, copied: impl Fn() + 'static) {
    let seq = state.seq.with(|seq| {
        *seq += 1;
        *seq
    });
    let answer = set_clipboard_text(value.to_string());
    spawn(async move {
        let written = answer.await != ClipboardWrite::Failed;
        if state.seq.with(|latest| *latest != seq) {
            return;
        }
        let status = if written {
            Status::Copied
        } else {
            Status::Error
        };
        state.status.set(status);
        state.stamp.set((status, seq));
        state.hint.set(if written {
            "Copied".into()
        } else {
            "Copy failed".into()
        });
        state
            .forced
            .set(Some(state.was_visible.with(|visible| *visible)));
        if let Some(task) = state.timer.with(Option::take) {
            task.cancel();
        }
        let task = owner.run(|| {
            set_timeout(RESET, move || {
                state.status.set(Status::Idle);
                // 指针还停着时不让提示又冒出来
                state
                    .forced
                    .set(state.hovered.get_untracked().then_some(false));
            })
        });
        state.timer.with(|timer| *timer = Some(task));
        if written {
            copied();
        }
    });
}

/// A read-only value that is copied when the row is pressed.
#[component]
pub fn InputCopy(props: InputCopyProps, cx: Scope<InputCopyEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let state = State {
        status: signal(Status::Idle),
        stamp: signal((Status::Idle, 0)),
        hovered: signal(false),
        forced: signal(None),
        wanted: signal(false),
        hint: signal(SharedString::from(IDLE_HINT)),
        was_visible: stored(false),
        seq: stored(0),
        timer: stored(None),
    };
    let owner = Owner::current();
    cleanup(move || {
        if let Some(Some(task)) = state.timer.try_with(Option::take) {
            task.cancel();
        }
    });
    let idle_hint = move || {
        if state.status.get_untracked() == Status::Idle {
            state.hint.set(IDLE_HINT.into());
        }
    };
    let (value, align) = (props.value, props.align);
    let align_left = move || align.get() == InputCopyAlign::Left;
    let variant = props.variant.get_untracked();
    let press = move |event: &PressEvent| {
        if props.disabled.get_untracked() {
            return;
        }
        if event.clicks == 0 {
            state.was_visible.with(|visible| *visible = false);
        }
        copy(state, owner.clone(), props.value.get_untracked(), move || {
            cx.emit(InputCopyEvent::Copy)
        });
    };
    let row = move || {
        let slot = use_context::<ButtonSlot>().unwrap_or_default();
        let dismiss = slot.on_press_down;
        let row = view()
            .role(AccessibilityRole::Button)
            .focusable(move || !props.disabled.get())
            .disabled(move || props.disabled.get())
            .optional_label(move || {
                Some(accessibility_name(state.status.get(), &props.label.get()))
            })
            .on_press_down(move |_: &PressEvent| {
                let visible = state
                    .forced
                    .get_untracked()
                    .unwrap_or_else(|| state.wanted.get_untracked());
                state.was_visible.with(|was| *was = visible);
                dismiss.iter().for_each(|handler| handler());
            })
            .on_press(press.clone())
            .w_full()
            .items_center()
            .cursor(Cursor::Pointer)
            .rounded(radius(|r| r.control))
            .focus_visible(|style| {
                style
                    .outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
                    .outline_offset(px(0.0))
            })
            .state_inline_style(move || {
                let style = StyleRefinement::default();
                Style::from(if align_left() {
                    style.flex_row_reverse()
                } else {
                    style.flex_row()
                })
            })
            .on_mouse_enter(move |_: &MouseEvent| state.hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| state.hovered.set(false));
        row.child(value_cell(value, align, state))
            .child(action_cell(variant, state))
    };
    let row = match variant {
        InputCopyVariant::Icon => tooltip()
            .content(move || state.hint.get())
            .side_offset(2.0)
            .delay_duration(Some(500.0))
            .open(move || state.forced.get())
            .on_open_change(move |open: &bool| {
                state.wanted.set(*open);
                if *open {
                    idle_hint();
                }
            })
            .child(dynamic(row))
            .into_element(),
        InputCopyVariant::Button => dynamic(row).into_element(),
    };
    view()
        .w_full()
        .gap(px(2.0))
        .opacity(move || if props.disabled.get() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if props.disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| {
            state.forced.set(None);
            idle_hint();
        })
        .on_mouse_leave(move |_: &MouseEvent| state.forced.set(None))
        .child(when(
            move || !props.label.get().is_empty(),
            move || {
                typed(view(), TextRole::Body, Weight::NORMAL)
                    .text_color(color(|p| p.muted_foreground))
                    .pl(move || -> Length {
                        px(if align_left() && !layout_rtl() { 4.0 } else { 0.0 }).into()
                    })
                    .pr(move || -> Length {
                        px(if align_left() && layout_rtl() { 4.0 } else { 0.0 }).into()
                    })
                    // 名称已经带上标签
                    .accessibility_elements_hidden(true)
                    .child(text(move || props.label.get()))
            },
        ))
        .child(row)
        .child(
            // 结果用文字宣布一次
            view()
                .absolute()
                .w(px(1.0))
                .h(px(1.0))
                .overflow_hidden()
                .opacity(0.0)
                .accessibility_live_region(|| LiveRegion::Polite)
                .child(text(move || match state.status.get() {
                    Status::Idle => SharedString::default(),
                    Status::Copied => "Copied".into(),
                    Status::Error => "Copy failed".into(),
                })),
        )
}

fn accessibility_name(status: Status, label: &str) -> SharedString {
    match status {
        Status::Copied => "Copied".into(),
        Status::Error => "Copy failed".into(),
        Status::Idle if label.is_empty() => IDLE_HINT.into(),
        Status::Idle => format!("Copy {label}").into(),
    }
}

/// 上下内边距,行高由它和文字撑出。
fn block_padding() -> f32 {
    match sizes(None).control {
        c if c > 28.0 => 8.0,
        _ => 4.0,
    }
}

fn value_cell(
    value: Prop<SharedString>,
    align: Prop<InputCopyAlign>,
    state: State,
) -> impl IntoElement {
    let align_left = move || align.get() == InputCopyAlign::Left;
    let mark = color_transition(view())
        .max_w_full()
        .min_w(px(0.0))
        .bg(move || -> AdaptiveColor {
            rgba(if state.hovered.get() {
                faded(palette().accent, 0.2)
            } else {
                0
            })
            .into()
        })
        .child(
            typed(
                text(move || value.get()),
                TextRole::Body,
                Weight::NORMAL,
            )
            .font_family(MONO.family)
            .text_color(color(|p| p.foreground))
            .select_none()
            .truncate(),
        );
    view()
        .flex_1()
        .min_w(px(0.0))
        .items_start()
        .py(move || -> Length { px(block_padding()).into() })
        .pl(move || -> Length {
            px(if align_left() && !layout_rtl() { 4.0 } else { 0.0 }).into()
        })
        .pr(move || -> Length {
            px(if align_left() && layout_rtl() { 4.0 } else { 0.0 }).into()
        })
        .child(mark)
}

/// 缩放:进场用弹簧回到原尺寸,退场缩到 `gone`;减少动态效果时不缩放。
fn scale_to(scale: &AnimatedValue, shown: bool, gone: f32) {
    if reduced_motion() {
        scale.set(1.0);
    } else if shown {
        travel(scale, 1.0, Tier::Fast);
    } else {
        leave(scale, gone, Tier::Fast);
    }
}

/// 勾或叉,挂载时沿笔画画出来。
pub(crate) fn drawn(mark: (&'static str, f32), hovered: Signal<bool>, fixed: bool) -> CanvasView {
    let (path, length) = mark;
    let offset = animated_value(if reduced_motion() { 0.0 } else { length });
    travel(&offset, 0.0, Tier::Fast);
    let width = animated_value(if fixed { HOVER_STROKE } else { STROKE_WIDTH });
    if !fixed {
        effect(move || {
            fade(
                &width,
                if hovered.get() {
                    HOVER_STROKE
                } else {
                    STROKE_WIDTH
                },
                Tier::Fast,
            );
        });
    }
    canvas(move || {
        Painter::new()
            .scale(MARK_SCALE, MARK_SCALE)
            .translate(-2.0, -2.0)
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round)
            .line_width(&width)
            .line_dash(&[px(length), px(length)])
            .line_dash_offset(&offset)
            .stroke_svg(path)
    })
    .size(px(ICON))
    .flex_shrink_0()
}

/// 叠在同一个格子里的两组内容:复制与结果,同时进出。
fn swapped<F: IntoElement, S: IntoElement>(
    state: State,
    copy: F,
    result: impl Fn(Status) -> S + 'static,
) -> impl IntoElement {
    let idle = computed(move || state.status.get() == Status::Idle);
    let copy_opacity = animated_value(1.0);
    let copy_scale = animated_value(1.0);
    let result_opacity = animated_value(0.0);
    let result_scale = animated_value(1.0);
    let stamp = computed(move || state.stamp.get());
    effect(move || {
        let (_, seq) = stamp.get();
        let idle = idle.get();
        if seq == 0 {
            return;
        }
        fade(&copy_opacity, if idle { 1.0 } else { 0.0 }, Tier::Fast);
        scale_to(&copy_scale, idle, 0.8);
        if idle {
            fade(&result_opacity, 0.0, Tier::Fast);
            scale_to(&result_scale, false, 0.8);
        } else {
            // 每次复制都从头进场
            result_opacity.set(0.0);
            result_scale.set(if reduced_motion() { 1.0 } else { 0.6 });
            fade(&result_opacity, 1.0, Tier::Fast);
            scale_to(&result_scale, true, 0.8);
        }
    });
    let layer = || view().col_start(1).row_start(1).items_center().justify_center();
    view()
        .grid()
        .child(
            layer()
                .bind_opacity(&copy_opacity)
                .bind_transform(TransformKind::Scale, &copy_scale)
                .child(copy),
        )
        .child(
            layer()
                .bind_opacity(&result_opacity)
                .bind_transform(TransformKind::Scale, &result_scale)
                .child(dynamic(move || {
                    let (status, seq) = stamp.get();
                    (seq > 0).then(|| view().child(result(status)))
                })),
        )
}

fn action_cell(variant: InputCopyVariant, state: State) -> impl IntoElement {
    let stroke = stroke_scope();
    effect(move || {
        let width = if state.hovered.get() {
            HOVER_STROKE
        } else {
            STROKE_WIDTH
        };
        fade(&stroke, width, Tier::Fast);
    });
    let copy_icon = || glyph_with(Glyph::Copy, Some(ICON), None);
    let error_ink = |status: Status| {
        move || -> Option<AdaptiveColor> {
            (status == Status::Error).then(|| rgba(palette().destructive).into())
        }
    };
    let content = match variant {
        InputCopyVariant::Icon => swapped(state, copy_icon(), move |status| {
            let mark = if status == Status::Error {
                CROSS
            } else {
                CHECK
            };
            let icon = view().child(drawn(mark, state.hovered, false));
            match error_ink(status)() {
                Some(_) => icon.text_color(color(|p| p.destructive)),
                None => icon,
            }
        })
        .into_element(),
        InputCopyVariant::Button => {
            // 每组文字下叠一份不可见的 Copied 占宽
            let group = |icon: AnyElement, label: &'static str| {
                view()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(icon)
                    .child(
                        view()
                            .grid()
                            .child(
                                view()
                                    .col_start(1)
                                    .row_start(1)
                                    .invisible()
                                    .accessibility_elements_hidden(true)
                                    .child(text("Copied")),
                            )
                            .child(view().col_start(1).row_start(1).child(text(label))),
                    )
            };
            swapped(
                state,
                group(copy_icon().into_element(), "Copy"),
                move |status| {
                    let (mark, label) = if status == Status::Error {
                        (CROSS, "Failed")
                    } else {
                        (CHECK, "Copied")
                    };
                    let row = group(drawn(mark, state.hovered, true).into_element(), label);
                    match error_ink(status)() {
                        Some(_) => row.text_color(color(|p| p.destructive)),
                        None => row,
                    }
                },
            )
            .into_element()
        }
    };
    color_transition(typed(view(), TextRole::Body, Weight::NORMAL))
        .flex_shrink_0()
        .px(px(6.0))
        .py(move || -> Length { px(block_padding()).into() })
        .items_center()
        .text_color(move || -> AdaptiveColor {
            rgba(if state.hovered.get() {
                palette().foreground
            } else {
                palette().muted_foreground
            })
            .into()
        })
        .accessibility_elements_hidden(true)
        .child(content)
}
