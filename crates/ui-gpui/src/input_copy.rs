//! `InputCopy`:显示一个值,点整行复制,结果原地显示 2 秒。
//! 手感记录见 `components/input-copy/craft.md`。
//!
//! ```ignore
//! InputCopy::new("install", "npm install @zerx-ui/react").label("Install command")
//! ```
//!
//! gpui 写剪贴板没有失败回报,所以没有网页版的"复制失败"状态。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Button as BaseButton, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ClipboardItem, Context, ElementId, MouseButton, SharedString,
    StyleRefinement, Task, Window, div, px,
};

use crate::glyphs::{Glyph, glyph};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, ease, swap, timed};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, focus_ring, resolve_size};
use crate::tokens::Timing;
use crate::tooltip::Tooltip;

/// 结果保留时长。
const RESET: Duration = Duration::from_millis(2000);
const TOOLTIP_DELAY: Duration = Duration::from_millis(500);
/// 网页版 `viewBox="2 4 20 16"` 里的对勾,换算到 24 网格。
const CHECK: Glyph = Glyph::Custom(&["M4.8 12l4.8 4.8L19.2 7.2"]);

/// 操作区的样子:只有图标,或图标加文字。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputCopyVariant {
    #[default]
    Icon,
    Button,
}

/// 操作区在值的哪一侧。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputCopyAlign {
    Left,
    #[default]
    Right,
}

/// 点整行即复制的只读值。
#[derive(IntoElement)]
pub struct InputCopy {
    id: ElementId,
    value: SharedString,
    label: Option<SharedString>,
    variant: InputCopyVariant,
    align: InputCopyAlign,
    size: Option<ZxSize>,
    disabled: bool,
    style: StyleRefinement,
    on_copy: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

impl InputCopy {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            label: None,
            variant: InputCopyVariant::default(),
            align: InputCopyAlign::default(),
            size: None,
            disabled: false,
            style: StyleRefinement::default(),
            on_copy: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.label = (!label.is_empty()).then_some(label);
        self
    }

    pub fn variant(mut self, variant: InputCopyVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn align(mut self, align: InputCopyAlign) -> Self {
        self.align = align;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 写进剪贴板后调用。
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }
}

impl Styled for InputCopy {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Default)]
struct CopyState {
    copied: bool,
    /// 每次复制加一:已经显示对勾时再复制,对勾重新进场。
    count: usize,
    /// 气泡里的文字。到期时不换,免得退场途中变字。
    confirmed: bool,
    /// 强制开关气泡;`None` 走正常的悬停。
    forced: Option<bool>,
    wanted: bool,
    hovered: bool,
    pointer_inside: bool,
    /// 指针按下那一刻气泡是否可见:按下后它会立即关掉。
    visible_at_press: bool,
    reset: Option<Task<()>>,
}

impl CopyState {
    fn copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copied = true;
        self.confirmed = true;
        self.count += 1;
        self.forced = Some(std::mem::take(&mut self.visible_at_press));
        self.reset = Some(cx.spawn_in(window, async move |state, cx| {
            cx.background_executor().timer(RESET).await;
            let _ = state.update(cx, |state, cx| {
                state.copied = false;
                state.reset = None;
                // 指针还停在上面时保持关闭,免得在静止的指针下又冒出提示。
                state.forced = state.pointer_inside.then_some(false);
                if !state.pointer_inside {
                    state.confirmed = false;
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl RenderOnce for InputCopy {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| input_copy(self, window, cx))
    }
}

fn input_copy(input: InputCopy, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let InputCopy {
        id,
        value,
        label,
        variant,
        align,
        size,
        disabled,
        style,
        on_copy,
    } = input;
    let state = window.use_keyed_state("zx-input-copy", cx, |_, _| CopyState::default());
    let (copied, count, confirmed, forced, hovered) = {
        let state = state.read(cx);
        (
            state.copied,
            state.count,
            state.confirmed,
            state.forced,
            state.hovered && !disabled,
        )
    };
    let hovered = hovered && !window.last_input_was_touch();
    let hover = timed(
        "zx-input-copy-hover",
        if hovered { 1. } else { 0. },
        Timing::COLOR,
        window,
        cx,
    );
    let focus = window
        .use_keyed_state("zx-input-copy-focus", cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let ringed = focus.is_focused(window) && window.last_input_was_keyboard() && !disabled;

    let zx = resolve_size(size, cx);
    let pad_y = match zx {
        ZxSize::Default => 8.,
        ZxSize::Compact => 4.,
    };
    let colors = cx.zx().colors();
    let foreground = color(colors.foreground);
    let muted = color(colors.muted_foreground);
    let tint = color_alpha(colors.accent, 0.2);
    let clear = color_alpha(colors.accent, 0.);
    let radius = cx.zx().radii().control;
    let action_color = ease(
        "zx-input-copy-action",
        if hovered { foreground } else { muted },
        Tier::Fast,
        window,
        cx,
    );
    let mark = ease(
        "zx-input-copy-mark",
        if hovered { tint } else { clear },
        Tier::Fast,
        window,
        cx,
    );
    let start = if align == InputCopyAlign::Left { 4. } else { 0. };

    let text = div()
        .debug_selector(|| "zx-input-copy-value".into())
        .flex_1()
        .min_w_0()
        .flex()
        .py(px(pad_y))
        .pl(px(start))
        .zx_mono()
        .text_color(foreground)
        .child(
            div()
                .debug_selector(|| "zx-input-copy-mark".into())
                .min_w_0()
                .truncate()
                .bg(mark)
                .child(value.clone()),
        );

    let status = (copied, if copied { count } else { 0 });
    let stroke = 1.5 + 0.5 * hover;
    let status_swap = swap(
        "zx-input-copy-status",
        status,
        move |&(copied, _): &(bool, usize)| {
            let icon = if copied { CHECK } else { Glyph::Copy };
            // 带文字的版本里对勾固定用 2 的线宽。
            let width = if copied && variant == InputCopyVariant::Button {
                2.
            } else {
                stroke
            };
            let icon = glyph(icon).stroke_width(width).size(px(14.));
            let item = div()
                .debug_selector(move || {
                    if copied {
                        "zx-input-copy-check".into()
                    } else {
                        "zx-input-copy-icon".into()
                    }
                })
                .flex()
                .items_center()
                .gap(px(6.))
                .child(icon);
            if variant == InputCopyVariant::Icon {
                return item;
            }
            // 底下垫一份看不见的 `Copied` 占宽,切换时行不动。
            item.child(
                div()
                    .relative()
                    .child(div().invisible().child("Copied"))
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .whitespace_nowrap()
                            .child(if copied { "Copied" } else { "Copy" }),
                    ),
            )
        },
    );
    let action = div()
        .debug_selector(|| "zx-input-copy-action".into())
        .flex_shrink_0()
        .flex()
        .items_center()
        .px(px(6.))
        .py(px(pad_y))
        .text_color(action_color)
        .child(status_swap);

    let name: SharedString = match (copied, &label) {
        (false, None) => "Copy to clipboard".into(),
        (false, Some(label)) => format!("Copy {label}").into(),
        (true, None) => "Copied".into(),
        (true, Some(label)) => format!("Copied {label}").into(),
    };
    let copy = {
        let state = state.clone();
        let value = value.clone();
        move |window: &mut Window, cx: &mut App| {
            cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()));
            state.update(cx, |state, cx| state.copy(window, cx));
            if let Some(on_copy) = &on_copy {
                on_copy(window, cx);
            }
        }
    };

    let mut button = BaseButton::new("zx-input-copy-button")
        .track_focus(&focus)
        .disabled(disabled)
        .aria_label(name)
        .debug_selector(|| "zx-input-copy-button".into())
        .relative()
        .flex()
        .items_center()
        .w_full()
        .rounded(px(radius))
        .when(ringed, |button| {
            button.child(focus_ring(cx).debug_selector(|| "zx-input-copy-ring".into()))
        });
    button = match align {
        InputCopyAlign::Right => button.child(text).child(action),
        InputCopyAlign::Left => button.child(action).child(text),
    };
    if !disabled {
        let hover_state = state.clone();
        let press_state = state.clone();
        button = button
            .cursor_pointer()
            .on_hover(move |over, _, cx| {
                hover_state.update(cx, |state, cx| {
                    state.hovered = *over;
                    cx.notify();
                })
            })
            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                press_state.update(cx, |state, _| {
                    state.visible_at_press = state.forced.unwrap_or(state.wanted);
                })
            })
            .on_click(move |_, window, cx| copy(window, cx));
    }

    let button = if variant == InputCopyVariant::Icon && !disabled {
        let wanted_state = state.clone();
        let hint = if confirmed {
            "Copied"
        } else {
            "Copy to clipboard"
        };
        let mut tooltip = Tooltip::new("zx-input-copy-tip")
            .content(hint)
            .side_offset(px(2.))
            .delay_duration(TOOLTIP_DELAY)
            .on_open_change(move |wanted, _, cx| {
                wanted_state.update(cx, |state, cx| {
                    state.wanted = wanted;
                    cx.notify();
                })
            });
        if let Some(open) = forced {
            tooltip = tooltip.open(open);
        }
        tooltip.child(button).into_any_element()
    } else {
        button.into_any_element()
    };

    let mut root = div()
        .id(id)
        .test_support()
        .debug_selector(|| "zx-input-copy".into())
        .flex()
        .flex_col()
        .gap(px(2.))
        .w_full()
        .min_w_0()
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .when(disabled, |root| root.opacity(0.5))
        .on_hover(move |inside, _, cx| {
            state.update(cx, |state, cx| {
                state.pointer_inside = *inside;
                if !inside {
                    state.forced = None;
                    if !state.copied {
                        state.confirmed = false;
                    }
                }
                cx.notify();
            })
        })
        .when_some(label, |root, label| {
            root.child(
                div()
                    .debug_selector(|| "zx-input-copy-label".into())
                    .pl(px(start))
                    .text_color(muted)
                    .child(label),
            )
        })
        .child(button);
    root.style().refine(&style);
    root
}
