//! `Checkbox`:细线方框,勾一笔画出。手感记录见 `components/checkbox/craft.md`;
//! 焦点、Tab、Space 与语义来自 `gpui_kit::base::Checkbox`。

use std::rc::Rc;

use gpui_kit::base::{Checkbox as BaseCheckbox, CheckboxState};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, FocusHandle, Hsla, InteractiveElement as _, IntoElement,
    KeyboardButton, LineCap, LineJoin, ParentElement as _, PathBuilder, PathStyle, Point,
    RenderOnce, SharedString, StatefulInteractiveElement as _, StrokeOptions, Styled as _, Window,
    canvas, div, point, px,
};

use crate::field::field_control;
use crate::primitives::{Tier, ease, timed};
use crate::selection::child_id;
use crate::theme::{ActiveZx as _, Radius, ZxSize, color, color_alpha, resolve_size};
use crate::tokens::{Curve, EASE_EXIT, Timing};

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// 复选框。
///
/// ```ignore
/// Checkbox::new("remember").aria_label("Remember this device")
/// ```
///
/// 放进 [`crate::Field`] 时,`FieldLabel::html_for` 与这里的 `id` 相同即可点标签切换。
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: Option<bool>,
    default_checked: bool,
    indeterminate: bool,
    disabled: bool,
    invalid: bool,
    size: Option<ZxSize>,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
    on_checked_change: Option<ChangeHandler>,
    lit: bool,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: None,
            default_checked: false,
            indeterminate: false,
            disabled: false,
            invalid: false,
            size: None,
            aria_label: None,
            focus: None,
            on_checked_change: None,
            lit: false,
        }
    }

    /// 受控状态,与 [`Self::on_checked_change`] 配合。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// 非受控时的初始状态。
    pub fn default_checked(mut self, checked: bool) -> Self {
        self.default_checked = checked;
        self
    }

    /// 用横线代替勾;点击时回调 `true`。
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 未选中与半选时边框变红。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 可访问名称。没有 `FieldLabel` 指向它时必填。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    /// 外层在提示「这个框可点」(指针在整个单元格上、键盘焦点在所在行)时加深描边。
    pub(crate) fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    /// 点击、Space 或点击关联标签时调用。
    pub fn on_checked_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_checked_change = Some(Rc::new(handler));
        self
    }
}

struct State {
    checked: bool,
    hovered: bool,
    /// 最后画过的图形是横线:取消时照原样收回。
    dash: bool,
    focus: FocusHandle,
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            checked,
            default_checked,
            indeterminate,
            disabled,
            invalid,
            size,
            aria_label,
            focus,
            on_checked_change,
            lit,
        } = self;
        let state = window.use_keyed_state(child_id(&id, "zx-checkbox"), cx, |_, cx| State {
            checked: default_checked,
            hovered: false,
            dash: indeterminate,
            focus: cx.focus_handle(),
        });
        let controlled = checked;
        let checked = controlled.unwrap_or_else(|| state.read(cx).checked);
        if checked || indeterminate {
            state.update(cx, |state, _| state.dash = indeterminate);
        }
        let dash = state.read(cx).dash;
        let focus = focus.unwrap_or_else(|| state.read(cx).focus.clone());

        let toggle: Toggle = Rc::new({
            let state = state.clone();
            move |window, cx| {
                let current = controlled.unwrap_or_else(|| state.read(cx).checked);
                let next = indeterminate || !current;
                if controlled.is_none() {
                    state.update(cx, |state, cx| {
                        state.checked = next;
                        cx.notify();
                    });
                }
                if let Some(handler) = &on_checked_change {
                    handler(next, window, cx);
                }
            }
        });
        let field = field_control(
            &id,
            &focus,
            checked,
            {
                let (toggle, focus) = (toggle.clone(), focus.clone());
                move |window, cx| {
                    if !disabled {
                        window.focus(&focus, cx);
                        toggle(window, cx);
                    }
                }
            },
            window,
            cx,
        );

        let zx = resolve_size(size, cx);
        let (side, mark, radius) = match zx {
            ZxSize::Default => (16.0, 18.0, 5.0),
            ZxSize::Compact => (14.0, 16.0, 4.0),
        };
        let theme = cx.zx();
        let radius = if theme.radius() == Radius::Sharp {
            0.0
        } else {
            radius
        };
        let palette = theme.colors();
        let foreground = color(palette.foreground);
        let ring = color(palette.focus_ring);
        let hovered = !disabled
            && !window.last_input_was_touch()
            && (state.read(cx).hovered || field.hovered);
        let border = if invalid && (!checked || indeterminate) {
            color_alpha(palette.destructive, 0.5)
        } else if hovered || (lit && !disabled && !checked && !indeterminate) {
            color_alpha(palette.foreground, 0.4)
        } else if checked || indeterminate {
            color_alpha(palette.foreground, 0.0)
        } else {
            color(palette.border)
        };
        let border = ease(child_id(&id, "zx-border"), border, Tier::Fast, window, cx);

        let check = draw_progress(
            child_id(&id, "zx-check"),
            checked && !indeterminate,
            window,
            cx,
        );
        let line = draw_progress(child_id(&id, "zx-dash"), indeterminate, window, cx);
        let mark_element = check_mark(
            if dash { line } else { check },
            dash,
            cx.reduce_motion(),
            foreground,
            mark,
        );

        let label = aria_label.or(field.label);
        let in_card = field.in_card;
        let ring_visible = !in_card && focus.is_focused(window) && window.last_input_was_keyboard();

        BaseCheckbox::new(id)
            .state(if indeterminate {
                CheckboxState::Indeterminate
            } else if checked {
                CheckboxState::Checked
            } else {
                CheckboxState::Unchecked
            })
            .disabled(disabled)
            .track_focus(&focus)
            .when_some(label, |this, label| this.accessibility_label(label))
            .when_some(field.description, |this, description| {
                this.aria_description(description)
            })
            .relative()
            .flex_shrink_0()
            .size(px(side))
            .when(field.first_line, |this| this.mt(px(2.)))
            .when(disabled, |this| this.opacity(0.5))
            .when(!disabled, |this| {
                this.cursor_pointer()
                    .on_hover({
                        let state = state.clone();
                        move |hovered, _, cx| {
                            state.update(cx, |state, cx| {
                                state.hovered = *hovered;
                                cx.notify();
                            })
                        }
                    })
                    .on_click(move |event, window, cx| {
                        cx.stop_propagation();
                        // Enter 留给表单提交;选择卡片整张是一个可选项,里面的 Enter 也切换。
                        let enter = matches!(
                            event,
                            ClickEvent::Keyboard(click) if click.button == KeyboardButton::Enter
                        );
                        if !enter || in_card {
                            toggle(window, cx);
                        }
                    })
            })
            .child(
                div()
                    .absolute()
                    .inset(px(0.))
                    .border(px(1.5))
                    .border_color(border)
                    .rounded(px(radius)),
            )
            .child(
                div()
                    .absolute()
                    .top(px((side - mark) / 2.0))
                    .left(px((side - mark) / 2.0))
                    .child(mark_element),
            )
            .when(ring_visible, |this| {
                this.child(
                    div()
                        .debug_selector(|| "zx-checkbox-focus".into())
                        .absolute()
                        .inset(px(-1.))
                        .border_1()
                        .border_color(ring)
                        .rounded(px(radius + 1.0)),
                )
            })
    }
}

/// 勾(或横线)画出了多少:画出用 `fast`,收回快一倍;减少动态效果时这个值用作不透明度。
pub(crate) fn draw_progress(
    id: ElementId,
    shown: bool,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let ease_out = Curve::Bezier(EASE_EXIT);
    let timing = if shown {
        Timing {
            duration: Tier::Fast.token().duration,
            curve: ease_out,
        }
    } else if cx.reduce_motion() {
        Timing {
            duration: Tier::Fast.token().exit,
            curve: ease_out,
        }
    } else {
        Timing::RETRACT
    };
    timed(id, if shown { 1.0 } else { 0.0 }, timing, window, cx)
}

/// 24 网格里的勾 `M6 12L10 16L18 8` 或横线 `M7 12H17`,描边 2。
/// `fade` 为真时整条画出、`progress` 作不透明度,否则按长度画前 `progress` 段。
pub(crate) fn check_mark(
    progress: f32,
    dash: bool,
    fade: bool,
    ink: Hsla,
    side: f32,
) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let progress = progress.clamp(0.0, 1.0);
            if progress <= 0.0 {
                return;
            }
            let (length, ink) = if fade {
                (1.0, ink.opacity(progress))
            } else {
                (progress, ink)
            };
            let scale = side / 24.0;
            let points: &[[f32; 2]] = if dash {
                &[[7.0, 12.0], [17.0, 12.0]]
            } else {
                &[[6.0, 12.0], [10.0, 16.0], [18.0, 8.0]]
            };
            let width = px(2.0 * scale);
            let mut path = PathBuilder::stroke(width).with_style(PathStyle::Stroke(
                StrokeOptions {
                    line_width: 2.0 * scale,
                    line_cap: LineCap::Round,
                    line_join: LineJoin::Round,
                    ..StrokeOptions::default()
                },
            ));
            let at = |[x, y]: [f32; 2]| -> Point<_> {
                bounds.origin + point(px(x * scale), px(y * scale))
            };
            let segment = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
            let total: f32 = points.windows(2).map(|p| segment(p[0], p[1])).sum();
            let mut left = total * length;
            path.move_to(at(points[0]));
            for pair in points.windows(2) {
                let (from, to) = (pair[0], pair[1]);
                let step = segment(from, to);
                let part = (left / step).min(1.0);
                path.line_to(at([
                    from[0] + (to[0] - from[0]) * part,
                    from[1] + (to[1] - from[1]) * part,
                ]));
                left -= step;
                if left <= 0.0 {
                    break;
                }
            }
            if let Ok(path) = path.build() {
                window.paint_path(path, ink);
            }
        },
    )
    .size(px(side))
}
