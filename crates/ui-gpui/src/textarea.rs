//! `Textarea`:多行文本框,高度随内容在 3 到 10 行之间增长。编辑能力来自 `gpui_kit::base`。
//! 手感记录见 `components/textarea/craft.md`。
//!
//! ```ignore
//! Textarea::new("feedback").placeholder("What worked, what didn’t?")
//! ```

use std::rc::Rc;

use gpui_kit::base::input::{
    IndentInline, InputAccessibility, InputBase, OutdentInline, TextareaMode, TextareaState,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, ElementId, Focusable as _, MouseButton, Role, SharedString,
    StyleRefinement, Window, px,
};

use crate::field::field_control;
use crate::input::{
    TOUCH_FONT, TextHandler, TextSync, field_colors, keep_unfocused, pad_x, set_hovered, sync_text,
    use_text,
};
use crate::primitives::{TextExt as _, TextRole, Weight};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size};

const MIN_ROWS: usize = 3;
const MAX_ROWS: usize = 10;

/// 多行文本框。值由组件自己保存;[`Self::value`] 变成受控。
///
/// `id` 同时是 [`crate::FieldLabel::html_for`] 指向的目标。默认宽 100%,`Tab` 移出焦点。
#[derive(IntoElement)]
pub struct Textarea {
    id: ElementId,
    size: Option<ZxSize>,
    style: StyleRefinement,
    value: Option<SharedString>,
    default_value: SharedString,
    placeholder: SharedString,
    label: Option<SharedString>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    max_rows: usize,
    on_value_change: Option<TextHandler>,
}

impl Textarea {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: None,
            style: StyleRefinement::default(),
            value: None,
            default_value: SharedString::default(),
            placeholder: SharedString::default(),
            label: None,
            invalid: false,
            disabled: false,
            read_only: false,
            max_rows: MAX_ROWS,
            on_value_change: None,
        }
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// 可访问名称。没有 `FieldLabel` 指向它时要给。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 能聚焦、选中和复制,不能改。
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    /// 长到这么多行后改为内部滚动,默认 10。首次建立时生效。
    pub fn max_rows(mut self, rows: usize) -> Self {
        self.max_rows = rows.max(MIN_ROWS);
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Textarea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| textarea(self, window, cx))
    }
}

fn textarea(input: Textarea, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
    let initial = input
        .value
        .clone()
        .unwrap_or_else(|| input.default_value.clone());
    let max_rows = input.max_rows;
    let holder = use_text::<TextareaMode>("zx-textarea", window, cx, move |window, cx| {
        TextareaState::new(window, cx)
            .auto_grow(MIN_ROWS, max_rows)
            .default_value(initial)
    });
    let state = holder.read(cx).state.clone();
    let focus = state.focus_handle(cx);
    let disabled = input.disabled;
    let weak = state.downgrade();
    let link = field_control(
        &input.id,
        &focus,
        false,
        move |window, cx| {
            if !disabled {
                let _ = weak.update(cx, |state, cx| state.focus(window, cx));
            }
        },
        window,
        cx,
    );
    let label = input.label.or(link.label);
    sync_text(
        &holder,
        TextSync {
            value: input.value,
            placeholder: input.placeholder.clone(),
            disabled,
            read_only: input.read_only,
            accessibility: InputAccessibility::new(Some(Role::MultilineTextInput))
                .with_label(label)
                .with_placeholder(
                    (!input.placeholder.is_empty()).then_some(input.placeholder),
                ),
            on_change: input.on_value_change,
            on_submit: None,
            on_blur: None,
        },
        window,
        cx,
    );

    let focused = focus.is_focused(window) && !disabled;
    let touch = window.last_input_was_touch();
    let hovered = holder.read(cx).hovered && !disabled && !touch;
    let (border, fill) = field_colors(hovered, focused, input.invalid, window, cx);
    let zx = resolve_size(input.size, cx);
    let pad_y = match zx {
        ZxSize::Default => 7.,
        ZxSize::Compact => 4.,
    };
    let radius = cx.zx().radii().control.min(16.);
    let foreground = color(cx.zx().colors().foreground);
    let hover_holder = holder.clone();
    let focus_state = state.downgrade();

    let mut frame = InputBase::new(input.id)
        .semantic_owner(state.entity_id())
        .focused(focused)
        .disabled(disabled)
        .flex()
        .w_full()
        .min_w_0()
        // 边框占 1px,左右内边距从外沿算。
        .px(px(pad_x(zx) - 1.))
        .py(px(pad_y))
        .border_1()
        .border_color(border)
        .bg(fill)
        .rounded(px(radius))
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .text_color(foreground)
        .when(touch, |frame| frame.text_size(px(TOUCH_FONT)))
        .when(disabled, |frame| frame.opacity(0.5).map(keep_unfocused))
        .when(!disabled, |frame| {
            frame
                .on_hover(move |over, _, cx| set_hovered(&hover_holder, *over, cx))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    let _ = focus_state.update(cx, |state, cx| state.focus(window, cx));
                    window.prevent_default();
                })
        })
        .when_some(link.description, |frame, description| {
            frame.role(Role::Group).aria_description(description)
        })
        // 引擎里 `Tab` 是缩进;网页的多行框是移出焦点。
        .capture_action(|_: &IndentInline, window, cx| {
            cx.stop_propagation();
            window.focus_next(cx);
        })
        .capture_action(|_: &OutdentInline, window, cx| {
            cx.stop_propagation();
            window.focus_prev(cx);
        })
        .child(state.clone());
    frame.style().refine(&input.style);
    frame
}
