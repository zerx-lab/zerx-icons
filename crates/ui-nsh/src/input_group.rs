//! 一组带标签的文本字段。手感记录见 `components/input-group/craft.md`。
//!
//! 没有滑动高亮:每个字段画自己的悬停和聚焦状态。

use nsh_core::element::input as editor;
use nsh_core::prelude::*;

use crate::field::faded;
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph_with, stroke_scope};
use crate::input::{DIMMED, TextValue, edge, editor_text, kinded};
use crate::primitives::{Tier, color_transition, fade};
use crate::theme::{Size, color, palette, radius, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

const WIDTH: f32 = 288.0;
/// 字段之间。
const STACK: f32 = 12.0;
/// 字段内标签、框、错误之间。
const TIGHT: f32 = 4.0;
/// 点亮时图标的线宽。
const LIT_STROKE: f32 = 2.0;
const ERROR_STROKE: f32 = 2.0;

#[derive(Clone, Copy)]
struct InGroup;

/// The props of [`InputGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupProps {
    /// Fixes every field in the group to one size step. Omitted, follows the surrounding size
    /// setting.
    pub size: Prop<Option<Size>>,
    /// InputFields, stacked.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A stack of labelled text fields.
#[component]
pub fn InputGroup(props: InputGroupProps) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    provide_context(InGroup);
    view()
        .w(px(WIDTH))
        .max_w_full()
        .gap(px(STACK))
        .child(props.children)
}

/// The props of [`InputField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputFieldProps {
    /// Label text, also the input's accessible name.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Hides the label visually and keeps it as the name.
    #[prop(default)]
    pub label_hidden: Prop<bool>,
    /// The controlled value.
    pub value: Prop<Option<SharedString>>,
    /// The starting value when uncontrolled.
    #[prop(default)]
    pub default_value: Prop<SharedString>,
    /// Hint shown while the field is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Icon before the text, 16px or 14px.
    pub icon: Prop<Option<Slot>>,
    /// Error message; marks the field invalid while set.
    #[prop(default)]
    pub error: Prop<SharedString>,
    /// Dims the field and ignores input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value can be focused and selected but not edited.
    #[prop(default)]
    pub read_only: Prop<bool>,
    /// Native input type such as email or password. Read once.
    #[prop(default)]
    pub r#type: Prop<SharedString>,
    /// Autofill hint, as the web's autocomplete values.
    #[prop(default)]
    pub auto_complete: Prop<SharedString>,
}

/// The events of an [`InputField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputFieldEvent {
    /// Every edit.
    ValueChange(SharedString),
    /// The return key.
    Submit(SharedString),
}

/// A labelled text field inside an [`InputGroup`].
#[component]
pub fn InputField(props: InputFieldProps, cx: Scope<InputFieldEvent>) -> impl IntoElement {
    use_context::<InGroup>().expect("InputField 要放在 <InputGroup> 里");
    let node = element_ref();
    let focused = signal(false);
    let hovered = signal(false);
    let disabled = move || props.disabled.get();
    let locked = move || props.disabled.get() || props.read_only.get();
    let invalid = move || !props.error.get().is_empty();
    let lit = computed(move || !disabled() && (hovered.get() || focused.get()));
    let value = TextValue::new(props.value, props.default_value.get_untracked());
    let focus_input = move || {
        if !disabled() {
            node.focus();
        }
    };

    let field = kinded(
        value.bind(editor_text(editor())),
        &props.r#type.get_untracked(),
        &props.auto_complete.get_untracked(),
    )
    .element_ref(&node)
    .placeholder(move || props.placeholder.get().to_string())
    .submit_behavior(SubmitBehavior::Submit)
    // 禁用时各平台的原生输入框仍可编辑,靠只读挡住
    .readonly(locked)
    .disabled(disabled)
    .optional_label(move || Some(props.label.get()).filter(|label| !label.is_empty()))
    .optional_accessibility_description(move || {
        Some(props.error.get()).filter(|error| !error.is_empty())
    })
    .accessibility_state(move || AccessibilityState {
        invalid: invalid(),
        ..AccessibilityState::default()
    })
    .on_change(move |text: &str| {
        if locked() {
            value.reject(text);
        } else {
            value.edit(text, |text| cx.emit(InputFieldEvent::ValueChange(text)));
        }
    })
    .on_submit(move |text: &str| cx.emit(InputFieldEvent::Submit(text.to_owned().into())))
    .on_focus(move || focused.set(true))
    .on_blur(move || focused.set(false))
    .flex_1()
    .min_w(px(0.0))
    .h_full()
    .p(px(0.0));

    let frame = color_transition(view())
        .flex_row()
        .items_center()
        .gap(move || -> Length { px(sizes(None).gap).into() })
        .h(move || -> Length { px(sizes(None).control).into() })
        // 1px 的线占掉 1px 内边距,文字起点不变
        .px(move || -> Length { px(sizes(None).pad_control - 1.0).into() })
        .border_1()
        .border_color(move || -> AdaptiveColor {
            rgba(edge(&palette(), focused.get(), invalid())).into()
        })
        .rounded(radius(|r| r.control))
        .bg(move || -> AdaptiveColor {
            rgba(if hovered.get() && !focused.get() && !disabled() {
                palette().hover
            } else {
                faded(palette().hover, 0.0)
            })
            .into()
        })
        .on_press(move |_: &PressEvent| focus_input())
        .child(leading_icon(props.icon, lit))
        .child(field);

    let label = when(
        move || !props.label_hidden.get(),
        move || {
            let words = move |weight: Weight| {
                typed(text(move || props.label.get()), TextRole::Body, weight)
                    .col_start(1)
                    .row_start(1)
            };
            view()
                .grid()
                .self_start()
                .max_w_full()
                .on_press(move |_: &PressEvent| focus_input())
                // 按半粗体占宽
                .child(
                    words(Weight::SEMIBOLD)
                        .invisible()
                        .accessibility_elements_hidden(true),
                )
                .child(words(Weight::NORMAL).text_color(move || -> AdaptiveColor {
                    let palette = palette();
                    rgba(if invalid() {
                        palette.destructive
                    } else {
                        palette.muted_foreground
                    })
                    .into()
                }))
        },
    );

    view()
        .w_full()
        .min_w(px(0.0))
        .gap(px(TIGHT))
        .cursor(Cursor::Text)
        .opacity(move || if disabled() { DIMMED } else { 1.0 })
        .pointer_events(move || {
            if disabled() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(label)
        .child(frame)
        .child(when(invalid, move || error_row(props.error)))
}

/// 图标:点亮时变前景色并加粗。
fn leading_icon(icon: Prop<Option<Slot>>, lit: Memo<bool>) -> impl IntoElement {
    let stroke = stroke_scope();
    effect(move || {
        let width = if lit.get() { LIT_STROKE } else { STROKE_WIDTH };
        fade(&stroke, width, Tier::Fast);
    });
    color_transition(view())
        .flex_shrink_0()
        .style_when(move || icon.get().is_none(), |style| style.hidden())
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if lit.get() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .accessibility_elements_hidden(true)
        .child(icon.place(|place| place.flex_shrink_0()))
}

fn error_row(error: Prop<SharedString>) -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap(move || -> Length { px(sizes(None).gap).into() })
        .text_color(color(|p| p.destructive))
        .child(dynamic(|| {
            glyph_with(
                Glyph::CircleAlert,
                Some(sizes(None).icon - 2.0),
                Some(ERROR_STROKE),
            )
        }))
        .child(
            typed(view(), TextRole::Caption, Weight::NORMAL)
                .flex_1()
                .min_w(px(0.0))
                .child(text(move || error.get())),
        )
}
