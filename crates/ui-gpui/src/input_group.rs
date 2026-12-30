//! `InputGroup` 与 `InputField`:一组带标签的文本字段。手感记录见 `components/input-group/craft.md`。
//!
//! ```ignore
//! InputGroup::new()
//!     .field(InputField::new("name", "Name").placeholder("Your name"))
//!     .field(InputField::new("email", "Email").input_type(InputType::Email).icon(MAIL))
//! ```
//!
//! `InputField` 只能经 [`InputGroup::field`] 放进组里。

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::input::{InputAccessibility, InputBase, InputMode, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ElementId, Focusable as _, MouseButton, Role, SharedString,
    StyleRefinement, Window, div, px,
};

use crate::field::{CIRCLE_ALERT, field_control};
use crate::glyphs::{Glyph, glyph};
use crate::input::{
    InputType, TOUCH_FONT, TextHandler, TextSync, field_colors, keep_unfocused, pad_x, sync_text,
    use_text,
};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, ease};
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size, scoped};

/// 组里的一个字段。指针在标签、框或错误上任一处,整个字段点亮。
pub struct InputField {
    id: ElementId,
    label: SharedString,
    label_hidden: bool,
    input_type: InputType,
    value: Option<SharedString>,
    default_value: SharedString,
    placeholder: SharedString,
    icon: Option<Glyph>,
    error: Option<SharedString>,
    disabled: bool,
    read_only: bool,
    on_value_change: Option<TextHandler>,
    on_submit: Option<TextHandler>,
}

impl InputField {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            label_hidden: false,
            input_type: InputType::default(),
            value: None,
            default_value: SharedString::default(),
            placeholder: SharedString::default(),
            icon: None,
            error: None,
            disabled: false,
            read_only: false,
            on_value_change: None,
            on_submit: None,
        }
    }

    /// 不画标签,名称保留。
    pub fn label_hidden(mut self, hidden: bool) -> Self {
        self.label_hidden = hidden;
        self
    }

    /// `text`、`email` 或 `password`。
    pub fn input_type(mut self, input_type: InputType) -> Self {
        self.input_type = input_type;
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

    /// 框内行首的图标,聚焦或悬停时变深变粗。
    pub fn icon(mut self, icon: Glyph) -> Self {
        self.icon = Some(icon);
        self
    }

    /// 错误文字;空字符串等于没有。
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        let error = error.into();
        self.error = (!error.is_empty()).then_some(error);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn on_value_change(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }

    /// 在框里按 `Enter` 时调用。
    pub fn on_submit(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }
}

/// 纵向排列的一组字段,宽 288px,间距 12px。
#[derive(IntoElement, Default)]
pub struct InputGroup {
    size: Option<ZxSize>,
    style: StyleRefinement,
    fields: Vec<InputField>,
}

impl InputGroup {
    pub fn new() -> Self {
        Self::default()
    }

    /// 组内所有字段一起变;不传时跟随外层。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn field(mut self, field: InputField) -> Self {
        self.fields.push(field);
        self
    }
}

impl Styled for InputGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InputGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div()
            .debug_selector(|| "zx-input-group".into())
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(288.))
            .max_w_full()
            .children(self.fields.into_iter().map(FieldView));
        root.style().refine(&self.style);
        scoped(root).size(self.size)
    }
}

#[derive(IntoElement)]
struct FieldView(InputField);

impl RenderOnce for FieldView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.0.id.clone();
        window.with_id(id, |window| input_field(self.0, window, cx))
    }
}

fn input_field(field: InputField, window: &mut Window, cx: &mut App) -> AnyElement {
    let kind = field.input_type;
    let initial = field
        .value
        .clone()
        .unwrap_or_else(|| field.default_value.clone());
    let holder = use_text::<InputMode>("zx-input-field", window, cx, move |window, cx| {
        InputState::new(window, cx)
            .default_value(initial)
            .masked(kind == InputType::Password)
    });
    let state = holder.read(cx).state.clone();
    let focus = state.focus_handle(cx);
    let disabled = field.disabled;
    let weak = state.downgrade();
    let focus_input = Rc::new(move |window: &mut Window, cx: &mut App| {
        if !disabled {
            let _ = weak.update(cx, |state, cx| state.focus(window, cx));
        }
    });
    let activate = focus_input.clone();
    field_control(
        &field.id,
        &focus,
        false,
        move |window, cx| activate(window, cx),
        window,
        cx,
    );
    let role = match kind {
        InputType::Email => Role::EmailInput,
        InputType::Password => Role::PasswordInput,
        _ => Role::TextInput,
    };
    sync_text(
        &holder,
        TextSync {
            value: field.value,
            placeholder: field.placeholder.clone(),
            disabled,
            read_only: field.read_only,
            accessibility: InputAccessibility::new(Some(role))
                .with_label(Some(field.label.clone()))
                .with_placeholder(
                    (!field.placeholder.is_empty()).then_some(field.placeholder),
                )
                .with_value_exposed(kind != InputType::Password),
            on_change: field.on_value_change,
            on_submit: field.on_submit,
            on_blur: None,
        },
        window,
        cx,
    );

    let focused = focus.is_focused(window) && !disabled;
    let touch = window.last_input_was_touch();
    let hovered = holder.read(cx).hovered && !disabled && !touch;
    let lit = hovered || focused;
    let (ring, fill) = field_colors(hovered, focused, field.error.is_some(), window, cx);
    let zx = resolve_size(None, cx);
    let sizes = zx.sizes();
    let (gap, error_icon) = match zx {
        ZxSize::Default => (8., 14.),
        ZxSize::Compact => (4., 12.),
    };
    let radius = cx.zx().radii().control;
    let colors = cx.zx().colors();
    let foreground = color(colors.foreground);
    let muted = color(colors.muted_foreground);
    let destructive = color(colors.destructive);
    let icon_color = ease(
        "zx-input-field-icon",
        if lit { foreground } else { muted },
        Tier::Fast,
        window,
        cx,
    );

    let label = (!field.label_hidden).then(|| {
        let text = field.label;
        let click = focus_input.clone();
        div()
            .id("zx-input-field-label")
            .debug_selector(|| "zx-input-field-label".into())
            .relative()
            .self_start()
            .max_w_full()
            .text_color(if field.error.is_some() {
                destructive
            } else {
                muted
            })
            // 看不见的粗体占住列宽,可见文字始终是常规字重。
            .child(
                div()
                    .invisible()
                    .zx_weight(Weight::Semibold)
                    .child(text.clone()),
            )
            .child(div().absolute().top_0().left_0().w_full().child(text))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .on_click(move |_, window, cx| click(window, cx))
    });

    let mut frame = InputBase::new("zx-input-field-control")
        .semantic_owner(state.entity_id())
        .focused(focused)
        .disabled(disabled)
        .flex()
        .items_center()
        .gap(px(gap))
        .w_full()
        .h(px(sizes.control))
        // 网页版的线是内环,不占布局;这里的边框占 1px,内边距相应减去。
        .px(px(pad_x(zx) - 1.))
        .border_1()
        .border_color(ring)
        .bg(fill)
        .rounded(px(radius))
        .text_color(foreground)
        .when(touch, |frame| frame.text_size(px(TOUCH_FONT)))
        .when_some(field.error.clone(), |frame, error| {
            frame.role(Role::Group).aria_description(error)
        })
        .when(disabled, |frame| frame.map(keep_unfocused))
        .when(!disabled, |frame| {
            let press = focus_input.clone();
            frame.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                press(window, cx);
                window.prevent_default();
            })
        });
    if let Some(icon) = field.icon {
        frame = frame.child(
            div()
                .debug_selector(|| "zx-input-field-icon".into())
                .flex_shrink_0()
                .text_color(icon_color)
                .child(glyph(icon).stroke_width(if lit { 2. } else { 1.5 })),
        );
    }
    let frame = frame.child(state.clone());

    let error = field.error.map(|error| {
        div()
            .id("zx-input-field-error")
            .debug_selector(|| "zx-input-field-error".into())
            .flex()
            .items_center()
            .gap(px(gap))
            .zx_text(TextRole::Caption, zx)
            .text_color(destructive)
            .child(
                div()
                    .flex_shrink_0()
                    .child(glyph(CIRCLE_ALERT).stroke_width(2.).size(px(error_icon))),
            )
            .child(div().min_w_0().child(error))
    });

    div()
        .id(field.id.clone())
        .test_support()
        .debug_selector({
            let id = field.id;
            move || format!("zx-input-field-{id}")
        })
        .flex()
        .flex_col()
        .gap(px(4.))
        .w_full()
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .when(disabled, |root| root.opacity(0.5))
        .when(!disabled, |root| {
            root.cursor_text().on_hover(move |over, _, cx| {
                crate::input::set_hovered(&holder, *over, cx);
            })
        })
        .children(label)
        .child(frame)
        .children(error)
        .into_any_element()
}
