//! 复选框。语义、点击与键盘来自 `nsh_base::checkbox`;手感记录见 `components/checkbox/craft.md`。
//! 方框与勾([`check_mark`])`CheckboxGroup` 的行也用。

use nsh_base::checkbox as base_checkbox;
use nsh_core::SvgPaint;
use nsh_core::canvas::{LineCap, LineJoin};
use nsh_core::element::{CanvasView, Painter};
use nsh_core::prelude::*;

use crate::field::{faded, field_control};
use crate::primitives::{Tier, color_transition, fade};
use crate::theme::{RadiusStyle, Size, color, config, palette, reduced_motion, scope_size};

/// 画布边长比方框大这么多,居中后四周各露一半。
const BLEED: f32 = 2.0;
const BORDER: f32 = 1.5;
/// 勾与横线,24 网格坐标,连同路径长度。
const CHECK: (&str, f32) = ("M6 12L10 16L18 8", 16.98);
const DASH: (&str, f32) = ("M7 12H17", 10.0);

/// 方框边长与圆角。
pub(crate) fn box_metrics(size: Size) -> (f32, f32) {
    let (side, radius) = match size {
        Size::Default => (16.0, 5.0),
        Size::Compact => (14.0, 4.0),
    };
    let sharp = config().radius == RadiusStyle::Sharp;
    (side, if sharp { 0.0 } else { radius })
}

/// 一条描边路径:`on` 时画出,否则收回;被另一个图形换掉时立即移除。挂载时不播放。
fn stroke(
    (path, length): (&'static str, f32),
    on: Memo<bool>,
    replaced: Memo<bool>,
    side: impl Fn() -> f32 + Copy + 'static,
) -> CanvasView {
    let initial = on.get_untracked();
    let offset = animated_value(if initial { 0.0 } else { length });
    let opacity = animated_value(if initial { 1.0 } else { 0.0 });
    let drawn = canvas(move || {
        let scale = side() / 24.0;
        Painter::new()
            .scale(scale, scale)
            .stroke_style_from_view(SvgPaint::CurrentColor)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round)
            .line_width(2.0)
            .line_dash(&[px(length), px(length)])
            .line_dash_offset(&offset)
            .stroke_svg(path)
    })
    .size(move || -> Length { px(side()).into() })
    .flex_shrink_0()
    .bind_opacity(&opacity)
    .text_color(color(|p| p.foreground));
    effect(move || {
        let (on, replaced) = (on.get(), replaced.get());
        untracked(|| {
            if on {
                if reduced_motion() {
                    offset.set(0.0);
                } else {
                    fade(&offset, 0.0, Tier::Fast);
                }
                fade(&opacity, 1.0, Tier::Fast);
            } else if replaced {
                offset.set(length);
                opacity.set(0.0);
            } else {
                if !reduced_motion() {
                    fade(&offset, length, Tier::Fast);
                }
                fade(&opacity, 0.0, Tier::Fast);
            }
        });
    });
    drawn
}

/// 盖在方框上的勾与横线,横线优先。方框要带 [`BORDER`] 宽的边框。
pub(crate) fn check_mark(
    checked: impl Fn() -> bool + 'static,
    indeterminate: impl Fn() -> bool + 'static,
    size: impl Fn() -> Size + Copy + 'static,
) -> View {
    let dash = computed(indeterminate);
    let check = computed(move || checked() && !dash.get());
    let side = move || box_metrics(size()).0 + BLEED;
    let layer = |mark: CanvasView| {
        view()
            .absolute()
            .inset(px(-BLEED / 2.0 - BORDER))
            .items_center()
            .justify_center()
            .pointer_events(PointerEvents::None)
            .child(mark)
    };
    view()
        .absolute()
        .inset(px(0.0))
        .pointer_events(PointerEvents::None)
        .child(layer(stroke(CHECK, check, dash, side)))
        .child(layer(stroke(DASH, dash, check, side)))
}

/// 方框的外形;边框颜色由调用方给。
pub(crate) fn check_box<V: Styled>(styled: V, size: impl Fn() -> Size + Copy + 'static) -> V {
    color_transition(styled)
        .w(move || -> Length { px(box_metrics(size()).0).into() })
        .h(move || -> Length { px(box_metrics(size()).0).into() })
        .flex_shrink_0()
        .rounded(move || -> Length { px(box_metrics(size()).1).into() })
        .border(px(BORDER))
}

/// The props of [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CheckboxProps {
    /// Controlled state. Pair it with onCheckedChange.
    pub checked: Prop<Option<bool>>,
    /// Initial state when uncontrolled. A box checked at mount does not animate.
    #[prop(default)]
    pub default_checked: Prop<bool>,
    /// Shows a dash instead of the check. Clicking it reports true.
    #[prop(default)]
    pub indeterminate: Prop<bool>,
    /// Dims the box and stops it from being focused or clicked.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Tints the unchecked border red and marks the box invalid.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// 16px or 14px box. Without it, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Lets a label name and toggle the box.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// Accessible name when there is no visible label.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
}

/// The events of a [`Checkbox`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CheckboxEvent {
    /// Every toggle by click, Space or the linked label.
    #[args(checked)]
    CheckedChange(bool),
}

/// A hairline square that darkens on hover and a check that draws itself.
#[component]
pub fn Checkbox(props: CheckboxProps, cx: Scope<CheckboxEvent>) -> impl IntoElement {
    let own = signal(props.default_checked.get_untracked());
    let checked = computed(move || props.checked.get().unwrap_or_else(|| own.get()));
    let set = move |next: bool| {
        if props.checked.get_untracked().is_none() {
            own.set(next);
        }
        cx.emit(CheckboxEvent::CheckedChange(next));
    };
    let field = field_control(
        move || props.id.get(),
        move || {
            if !props.disabled.get_untracked() {
                set(props.indeterminate.get_untracked() || !checked.get_untracked());
            }
        },
    );
    effect(move || field.set_checked(checked.get()));

    let size = scope_size(move || props.size.get());
    let hovered = signal(false);
    let border = move || -> AdaptiveColor {
        let palette = palette();
        let disabled = props.disabled.get();
        let mixed = props.indeterminate.get();
        rgba(
            if props.invalid.get() && (mixed || !checked.get()) {
                faded(palette.destructive, 0.5)
            } else if !disabled && (hovered.get() || field.hovered()) {
                faded(palette.foreground, 0.4)
            } else if mixed || checked.get() {
                0
            } else {
                palette.border
            },
        )
        .into()
    };

    check_box(base_checkbox(), size)
        .checked(move || checked.get())
        .indeterminate(props.indeterminate)
        .disabled(props.disabled)
        .invalid(props.invalid)
        .accessibility_label(move || field.name(props.aria_label.get()))
        .accessibility_description(move || field.description().unwrap_or_default())
        .on_change(move |next: &bool| set(*next))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .mt(move || -> Length { px(field.inset_top()).into() })
        .border_color(border)
        .opacity(move || if props.disabled.get() { 0.5_f32 } else { 1.0 })
        .cursor_pointer()
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(0.0))
        })
        .child(check_mark(
            move || checked.get(),
            move || props.indeterminate.get(),
            size,
        ))
}
