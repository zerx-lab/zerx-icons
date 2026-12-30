//! 多行文本框。手感记录见 `components/textarea/craft.md`。
//!
//! 高度随内容增长由原生多行输入框做,这里只给上下限。

use nsh_core::element::input as editor;
use nsh_core::prelude::*;

use crate::field::field_control;
use crate::input::{TextValue, boxed, editor_text, fill_width};
use crate::theme::{Size, radii, scope_size, sizes};
use crate::typography::{TextRole, type_role};

#[cfg(test)]
mod tests;

const MIN_LINES: f32 = 3.0;
const MAX_LINES: f32 = 10.0;
/// pill 圆角在大框上像气泡,封顶。
const MAX_RADIUS: f32 = 16.0;

/// 上下内边距:让首行和同档 Input 里的文字对齐。
fn block_padding() -> f32 {
    (sizes(None).control - 2.0 - type_role(TextRole::Body).line_height) / 2.0
}

/// `lines` 行时含边框的高度。
fn height_of(lines: f32) -> f32 {
    lines * type_role(TextRole::Body).line_height + 2.0 * block_padding() + 2.0
}

/// The props of [`Textarea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextareaProps {
    /// The controlled value.
    pub value: Prop<Option<SharedString>>,
    /// The starting value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Hint shown while the field is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Fixes text and padding to one size step. Omitted, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Marks the value as invalid: red border while not focused.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Dims the field and ignores input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The text can be focused and selected but not edited.
    #[prop(default)]
    pub read_only: Prop<bool>,
    /// Id of the textarea, for a FieldLabel to point at.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// Accessible name when there is no visible label.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Focuses the field when it appears.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Longest text that can be typed.
    pub max_length: Prop<Option<u32>>,
}

/// The events of a [`Textarea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextareaEvent {
    /// Every edit.
    ValueChange(SharedString),
}

/// A multi-line text field that grows from three lines to ten, then scrolls.
#[component]
pub fn Textarea(props: TextareaProps, cx: Scope<TextareaEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let node = element_ref();
    let control = field_control(
        move || props.id.get(),
        move || {
            if !props.disabled.get_untracked() {
                node.focus();
            }
        },
    );
    let value = TextValue::new(props.value, props.default_value.get_untracked());
    let locked = move || props.disabled.get() || props.read_only.get();
    let mut field = value
        .bind(editor_text(editor()))
        .element_ref(&node)
        .multiline(true)
        .placeholder(move || props.placeholder.get().to_string())
        .auto_focus(move || props.auto_focus.get())
        .readonly(locked)
        .disabled(move || props.disabled.get())
        .optional_label(move || control.name(props.aria_label.get()))
        .optional_accessibility_description(move || control.description())
        .accessibility_state(move || AccessibilityState {
            invalid: props.invalid.get(),
            ..AccessibilityState::default()
        })
        .on_change(move |text: &str| {
            if locked() {
                value.reject(text);
            } else {
                value.edit(text, |text| cx.emit(TextareaEvent::ValueChange(text)));
            }
        });
    if let Some(length) = props.max_length.get_untracked() {
        field = field.max_length(length);
    }
    let (field, _) = boxed(
        field,
        move || props.invalid.get(),
        move || props.disabled.get(),
    );
    fill_width(field, control)
        .min_w(px(0.0))
        .min_h(move || -> Length { px(height_of(MIN_LINES)).into() })
        .max_h(move || -> Length { px(height_of(MAX_LINES)).into() })
        .py(move || -> Length { px(block_padding()).into() })
        .px(move || -> Length { px(sizes(None).pad_control).into() })
        .rounded(move || -> Length { px(radii().control.min(MAX_RADIUS)).into() })
}
