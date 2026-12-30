//! `NumberField`:数字输入框,带长按连发的步进按钮和可横向拖动改值的标签。
//! 手感记录见 `components/number-field/craft.md`。
//!
//! ```ignore
//! NumberField::new("duration")
//!     .scrub_label("Duration")
//!     .format(NumberFormat::Unit("ms"))
//!     .default_value(200.0)
//! ```
//!
//! 格式化与解析固定按 en-US。

use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::base::actions::{SelectDown, SelectUp};
use gpui_kit::base::input::{
    Escape, InputAccessibility, InputBase, InputMode, InputState, MoveDown, MoveEnd, MoveHome,
    MovePageDown, MovePageUp, MoveUp, SignatureHelpNext, SignatureHelpPrevious,
};
use gpui_kit::base::{A11yDisabledExt as _, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, CursorStyle, DispatchPhase, ElementId, Entity,
    FontFeatures, Focusable as _, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Role, SharedString, StyleRefinement, Subscription,
    Task, Window, canvas, div, px,
};

use crate::field::field_control;
use crate::glyphs::{Glyph, glyph};
use crate::input::{
    TOUCH_FONT, TextSync, decimals_of, field_colors, keep_unfocused, pad_x, round_to, set_hovered,
    step_on_grid, sync_text, use_text,
};
use crate::primitives::{Group, Highlight, TextExt as _, TextRole, Tier, Weight, ease};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size};

const HOLD_DELAY: Duration = Duration::from_millis(400);
const HOLD_INTERVAL: Duration = Duration::from_millis(60);

/// 显示格式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberFormat {
    /// 千分位,最多 3 位小数。
    #[default]
    Decimal,
    /// 美元:`$24.00`。
    Currency,
    /// `0.25` 显示 `25%`,步长默认 0.01。
    Percent,
    /// 数字后跟单位:`Unit("ms")` 显示 `200 ms`。
    Unit(&'static str),
}

impl NumberFormat {
    /// 提交时保留的小数位。
    const fn precision(self) -> usize {
        match self {
            Self::Decimal | Self::Unit(_) => 3,
            Self::Currency | Self::Percent => 2,
        }
    }
}

/// 按 en-US 格式化;空值是空字符串。
pub fn format_number(value: Option<f64>, format: NumberFormat) -> String {
    let Some(value) = value else {
        return String::new();
    };
    let (scaled, places) = match format {
        NumberFormat::Percent => (value * 100., 0),
        NumberFormat::Currency => (value, 2),
        NumberFormat::Decimal | NumberFormat::Unit(_) => (value, 3),
    };
    let mut digits = format!("{:.places$}", scaled.abs());
    if digits.contains('.') && format != NumberFormat::Currency {
        digits.truncate(digits.trim_end_matches('0').trim_end_matches('.').len());
    }
    let negative = scaled < 0. && digits.chars().any(|c| matches!(c, '1'..='9'));
    let integer = digits.find('.').unwrap_or(digits.len());
    let mut at = integer;
    while at > 3 {
        at -= 3;
        digits.insert(at, ',');
    }
    let sign = if negative { "-" } else { "" };
    match format {
        NumberFormat::Decimal => format!("{sign}{digits}"),
        NumberFormat::Currency => format!("{sign}${digits}"),
        NumberFormat::Percent => format!("{sign}{digits}%"),
        NumberFormat::Unit(unit) => format!("{sign}{digits} {unit}"),
    }
}

/// 解析输入框里的文字:`None` 是解析失败,`Some(None)` 是空字段。
/// 货币符号、单位和分组符忽略;`percent` 时除以 100。
pub fn parse_number(text: &str, percent: bool) -> Option<Option<f64>> {
    let text = text.trim();
    if text.is_empty() {
        return Some(None);
    }
    let digits: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let value: f64 = digits.parse().ok().filter(|value: &f64| value.is_finite())?;
    let value = if text.contains(['-', '−']) {
        -value
    } else {
        value
    };
    Some(Some(if percent { value / 100. } else { value }))
}

/// 一步走多远:`Shift` 大步,`Alt` 小步。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Amount {
    Normal,
    Large,
    Small,
}

impl Amount {
    fn from_modifiers(modifiers: Modifiers) -> Self {
        if modifiers.shift {
            Self::Large
        } else if modifiers.alt {
            Self::Small
        } else {
            Self::Normal
        }
    }
}

#[derive(Clone, Copy)]
struct Config {
    min: Option<f64>,
    max: Option<f64>,
    step: f64,
    large: f64,
    small: f64,
    format: NumberFormat,
    /// 禁用或只读。
    locked: bool,
}

impl Config {
    fn clamp(&self, value: f64) -> f64 {
        let value = self.min.map_or(value, |min| value.max(min));
        self.max.map_or(value, |max| value.min(max))
    }

    fn at_bound(&self, value: Option<f64>, direction: f64) -> bool {
        value.is_some_and(|value| {
            if direction > 0. {
                self.max.is_some_and(|max| value >= max)
            } else {
                self.min.is_some_and(|min| value <= min)
            }
        })
    }

    fn stepped(&self, from: Option<f64>, direction: f64, amount: Amount) -> f64 {
        let amount = match amount {
            Amount::Normal => self.step,
            Amount::Large => self.large,
            Amount::Small => self.small,
        };
        let base = self.min.unwrap_or(0.);
        self.clamp(step_on_grid(from.unwrap_or(0.), direction, amount, base))
    }
}

type ChangeHandler = Rc<dyn Fn(Option<f64>, &mut Window, &mut App)>;

struct Scrub {
    x: Pixels,
    travelled: f32,
    stepped: bool,
}

struct NumberState {
    value: Option<f64>,
    controlled: bool,
    config: Config,
    on_change: Option<ChangeHandler>,
    /// 打过字、还没提交。
    draft: bool,
    /// 正按住的按钮与它的连发任务。
    pressed: Option<usize>,
    hold: Option<Task<()>>,
    hovered: [bool; 2],
    scrub: Option<Scrub>,
    /// 拖过的那次松手带来的点击不聚焦输入框。
    swallow_click: bool,
    scrub_hovered: bool,
    _activation: Subscription,
}

impl NumberState {
    fn release(&mut self, cx: &mut Context<Self>) {
        if self.pressed.take().is_some() || self.hold.take().is_some() {
            cx.notify();
        }
    }
}

/// 状态和它的输入框。
#[derive(Clone)]
struct Handles {
    number: Entity<NumberState>,
    input: Entity<InputState>,
}

impl Handles {
    fn current(&self, cx: &App) -> Option<f64> {
        let number = self.number.read(cx);
        if number.draft {
            let percent = number.config.format == NumberFormat::Percent;
            if let Some(typed) = parse_number(&self.input.read(cx).value(), percent) {
                return typed;
            }
        }
        number.value
    }

    /// 结束草稿,把值交给调用方。受控时保留父级的值,等它传回来。
    fn apply(&self, next: Option<f64>, window: &mut Window, cx: &mut App) {
        let handler = self.number.update(cx, |number, cx| {
            number.draft = false;
            cx.notify();
            if number.value == next {
                return None;
            }
            if !number.controlled {
                number.value = next;
            }
            number.on_change.clone()
        });
        self.reflect(window, cx);
        if let Some(handler) = handler {
            handler(next, window, cx);
        }
    }

    /// 朝 `direction` 走 `count` 步。
    fn step(
        &self,
        direction: f64,
        amount: Amount,
        count: usize,
        window: &mut Window,
        cx: &mut App,
    ) {
        let config = self.number.read(cx).config;
        if config.locked || count == 0 {
            return;
        }
        let mut next = self.current(cx);
        for _ in 0..count {
            next = Some(config.stepped(next, direction, amount));
        }
        self.apply(next, window, cx);
    }

    /// 提交草稿;解析不了的退回原值。
    fn commit(&self, window: &mut Window, cx: &mut App) {
        let number = self.number.read(cx);
        if !number.draft {
            return;
        }
        let config = number.config;
        let text = self.input.read(cx).value();
        match parse_number(&text, config.format == NumberFormat::Percent) {
            Some(typed) => {
                let next = typed.map(|value| {
                    let places = config.format.precision().max(decimals_of(config.step));
                    config.clamp(round_to(value, places))
                });
                self.apply(next, window, cx);
            }
            None => self.discard(window, cx),
        }
    }

    fn discard(&self, window: &mut Window, cx: &mut App) {
        self.number.update(cx, |number, cx| {
            number.draft = false;
            cx.notify();
        });
        self.reflect(window, cx);
    }

    /// 草稿结束时当场把框里的文字改回当前值,不等下一帧:同一次按键可能紧跟着一个
    /// 不改内容的 `Change`,按旧文字会又被当成草稿。
    fn reflect(&self, window: &mut Window, cx: &mut App) {
        let number = self.number.read(cx);
        let shown = format_number(number.value, number.config.format);
        self.input.update(cx, |input, cx| {
            if !input.is_composing() && *input.text() != shown.as_str() {
                input.set_value(shown, window, cx);
            }
        });
    }

    /// 按下步进按钮:走一步,400ms 后每 60ms 一步,直到松开。
    fn press(&self, index: usize, direction: f64, amount: Amount, window: &mut Window, cx: &mut App) {
        self.step(direction, amount, 1, window, cx);
        let handles = self.clone();
        let task = window.spawn(cx, async move |cx| {
            let mut wait = HOLD_DELAY;
            loop {
                cx.background_executor().timer(wait).await;
                wait = HOLD_INTERVAL;
                if cx
                    .update(|window, cx| handles.step(direction, amount, 1, window, cx))
                    .is_err()
                {
                    return;
                }
            }
        });
        self.number.update(cx, |number, cx| {
            number.pressed = Some(index);
            number.hold = Some(task);
            cx.notify();
        });
    }

    fn release(&self, cx: &mut App) {
        self.number.update(cx, |number, cx| number.release(cx));
    }

    fn scrub_to(
        &self,
        event: &MouseMoveEvent,
        pixels_per_step: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        let steps = self.number.update(cx, |number, _| {
            let scrub = number.scrub.as_mut()?;
            scrub.travelled += (event.position.x - scrub.x).as_f32();
            scrub.x = event.position.x;
            let steps = (scrub.travelled / pixels_per_step).trunc();
            scrub.travelled -= steps * pixels_per_step;
            scrub.stepped |= steps != 0.;
            Some(steps)
        });
        let Some(steps) = steps else { return };
        if event.pressed_button != Some(MouseButton::Left) {
            self.end_scrub(cx);
            return;
        }
        let amount = Amount::from_modifiers(event.modifiers);
        self.step(steps.signum().into(), amount, steps.abs() as usize, window, cx);
    }

    fn end_scrub(&self, cx: &mut App) {
        self.number.update(cx, |number, cx| {
            if let Some(scrub) = number.scrub.take() {
                number.swallow_click = scrub.stepped;
                cx.notify();
            }
        });
    }
}

/// 数字输入框。值是 `Option<f64>`,`None` 是空字段;[`Self::value`] 变成受控。
///
/// `id` 同时是 [`crate::FieldLabel::html_for`] 指向的目标。默认宽 100%。
#[derive(IntoElement)]
pub struct NumberField {
    id: ElementId,
    value: Option<Option<f64>>,
    default_value: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    step: Option<f64>,
    large_step: Option<f64>,
    small_step: Option<f64>,
    format: NumberFormat,
    size: Option<ZxSize>,
    steppers: bool,
    disabled: bool,
    read_only: bool,
    invalid: bool,
    placeholder: SharedString,
    label: Option<SharedString>,
    scrub_label: Option<SharedString>,
    pixels_per_step: f32,
    style: StyleRefinement,
    on_value_change: Option<ChangeHandler>,
}

impl NumberField {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
            default_value: None,
            min: None,
            max: None,
            step: None,
            large_step: None,
            small_step: None,
            format: NumberFormat::default(),
            size: None,
            steppers: true,
            disabled: false,
            read_only: false,
            invalid: false,
            placeholder: SharedString::default(),
            label: None,
            scrub_label: None,
            pixels_per_step: 4.,
            style: StyleRefinement::default(),
            on_value_change: None,
        }
    }

    pub fn value(mut self, value: impl Into<Option<f64>>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn default_value(mut self, value: impl Into<Option<f64>>) -> Self {
        self.default_value = value.into();
        self
    }

    pub fn min(mut self, min: impl Into<Option<f64>>) -> Self {
        self.min = min.into();
        self
    }

    pub fn max(mut self, max: impl Into<Option<f64>>) -> Self {
        self.max = max.into();
        self
    }

    /// 默认 1,百分比格式默认 0.01。
    pub fn step(mut self, step: impl Into<Option<f64>>) -> Self {
        self.step = step.into();
        self
    }

    /// `Shift` 与 `PageUp`/`PageDown` 的步长,默认 `step × 10`。
    pub fn large_step(mut self, step: f64) -> Self {
        self.large_step = Some(step);
        self
    }

    /// `Alt` 的步长,默认 `step / 10`。
    pub fn small_step(mut self, step: f64) -> Self {
        self.small_step = Some(step);
        self
    }

    pub fn format(mut self, format: NumberFormat) -> Self {
        self.format = format;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn steppers(mut self, steppers: bool) -> Self {
        self.steppers = steppers;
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

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 在框上方放一个可横向拖动改值的标签。
    pub fn scrub_label(mut self, label: impl Into<SharedString>) -> Self {
        self.scrub_label = Some(label.into());
        self
    }

    /// 拖多少像素走一步,默认 4。
    pub fn pixels_per_step(mut self, pixels: f32) -> Self {
        self.pixels_per_step = pixels.max(1.);
        self
    }

    /// 步进、拖动和提交草稿(失焦或 `Enter`)时调用。
    pub fn on_value_change(
        mut self,
        handler: impl Fn(Option<f64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_value_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for NumberField {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| number_field(self, window, cx))
    }
}

fn number_field(
    field: NumberField,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let step = field.step.filter(|step| *step > 0.).unwrap_or(
        if field.format == NumberFormat::Percent {
            0.01
        } else {
            1.
        },
    );
    let config = Config {
        min: field.min,
        max: field.max,
        step,
        large: field.large_step.unwrap_or(step * 10.),
        small: field.small_step.unwrap_or(step / 10.),
        format: field.format,
        locked: field.disabled || field.read_only,
    };
    let initial = field.value.unwrap_or(field.default_value);
    let number = window.use_keyed_state("zx-number-field", cx, |window, cx| NumberState {
        value: initial,
        controlled: false,
        config,
        on_change: None,
        draft: false,
        pressed: None,
        hold: None,
        hovered: [false; 2],
        scrub: None,
        swallow_click: false,
        scrub_hovered: false,
        // 窗口失焦时收不到松开,连发要停。
        _activation: cx.observe_window_activation(window, |state: &mut NumberState, window, cx| {
            if !window.is_window_active() {
                state.release(cx);
            }
        }),
    });
    number.update(cx, |state, _| {
        state.controlled = field.value.is_some();
        if let Some(value) = field.value {
            state.value = value;
        }
        state.config = config;
        state.on_change = field.on_value_change;
    });

    let shown: SharedString = format_number(number.read(cx).value, field.format).into();
    let text = shown.clone();
    let holder = use_text::<InputMode>("zx-number-field-text", window, cx, move |window, cx| {
        InputState::new(window, cx)
            .default_value(text)
            .autocorrect(false)
    });
    let input = holder.read(cx).state.clone();
    let handles = Handles {
        number: number.clone(),
        input: input.clone(),
    };
    let focus = input.focus_handle(cx);
    let disabled = field.disabled;
    let focus_input = {
        let input = input.downgrade();
        Rc::new(move |window: &mut Window, cx: &mut App| {
            if !disabled {
                let _ = input.update(cx, |input, cx| input.focus(window, cx));
            }
        })
    };
    let activate = focus_input.clone();
    let link = field_control(
        &field.id,
        &focus,
        false,
        move |window, cx| activate(window, cx),
        window,
        cx,
    );
    let label = field
        .label
        .or(link.label)
        .or_else(|| field.scrub_label.clone());
    let draft = number.read(cx).draft;
    let typed = handles.clone();
    let submit = handles.clone();
    let blur = handles.clone();
    sync_text(
        &holder,
        TextSync {
            value: (!draft).then_some(shown),
            placeholder: field.placeholder.clone(),
            disabled,
            read_only: field.read_only,
            accessibility: InputAccessibility::new(Some(Role::SpinButton))
                .with_label(label)
                .with_placeholder(
                    (!field.placeholder.is_empty()).then_some(field.placeholder),
                ),
            on_change: Some(Rc::new(move |_, _, cx| {
                typed.number.update(cx, |number, cx| {
                    number.draft = true;
                    cx.notify();
                })
            })),
            on_submit: Some(Rc::new(move |_, window, cx| submit.commit(window, cx))),
            on_blur: Some(Rc::new(move |_, window, cx| blur.commit(window, cx))),
        },
        window,
        cx,
    );

    let focused = focus.is_focused(window) && !disabled;
    let touch = window.last_input_was_touch();
    let hovered = holder.read(cx).hovered && !disabled && !touch;
    let (border, fill) = field_colors(hovered, focused, field.invalid, window, cx);
    let zx = resolve_size(field.size, cx);
    let sizes = zx.sizes();
    let (side, inset, pad_end) = match zx {
        ZxSize::Default => (28., 4., 68.),
        ZxSize::Compact => (24., 2., 54.),
    };
    let pad = pad_x(zx);
    let radius = cx.zx().radii().control;
    let foreground = color(cx.zx().colors().foreground);
    let tabular = FontFeatures(Arc::new(vec![("tnum".into(), 1)]));
    let hover_holder = holder.clone();
    let press_focus = focus_input.clone();

    let mut frame = InputBase::new("zx-number-field-input")
        .semantic_owner(input.entity_id())
        .focused(focused)
        .disabled(disabled)
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .h(px(sizes.control))
        .pl(px(pad - 1.))
        .pr(px(if field.steppers { pad_end } else { pad } - 1.))
        .border_1()
        .border_color(border)
        .bg(fill)
        .rounded(px(radius))
        .zx_text(TextRole::Body, zx)
        .zx_weight(Weight::Normal)
        .font_features(tabular)
        .text_color(foreground)
        .when(touch, |frame| frame.text_size(px(TOUCH_FONT)))
        .when(disabled, |frame| frame.opacity(0.5).map(keep_unfocused))
        .when(!disabled, |frame| {
            frame
                .on_hover(move |over, _, cx| set_hovered(&hover_holder, *over, cx))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    press_focus(window, cx);
                    window.prevent_default();
                })
        })
        .when_some(link.description, |frame, description| {
            frame.role(Role::Group).aria_description(description)
        });

    if !config.locked {
        macro_rules! stepping {
            ($action:ty, $direction:expr, $amount:expr) => {{
                let handles = handles.clone();
                frame = frame.capture_action(move |_: &$action, window, cx| {
                    if handles.input.read(cx).is_composing() {
                        return;
                    }
                    cx.stop_propagation();
                    handles.step($direction, $amount, 1, window, cx);
                });
            }};
        }
        macro_rules! jumping {
            ($action:ty, $bound:expr) => {
                if let Some(bound) = $bound {
                    let handles = handles.clone();
                    frame = frame.capture_action(move |_: &$action, window, cx| {
                        cx.stop_propagation();
                        handles.apply(Some(bound), window, cx);
                    });
                }
            };
        }
        stepping!(MoveUp, 1., Amount::Normal);
        stepping!(MoveDown, -1., Amount::Normal);
        stepping!(SelectUp, 1., Amount::Large);
        stepping!(SelectDown, -1., Amount::Large);
        stepping!(MovePageUp, 1., Amount::Large);
        stepping!(MovePageDown, -1., Amount::Large);
        stepping!(SignatureHelpPrevious, 1., Amount::Small);
        stepping!(SignatureHelpNext, -1., Amount::Small);
        jumping!(MoveHome, config.min);
        jumping!(MoveEnd, config.max);
    }
    // 有草稿时 `Escape` 只丢弃草稿;没有时放行给外层(比如关对话框)。
    let escape = handles.clone();
    frame = frame
        .capture_action(move |_: &Escape, window, cx| {
            if escape.number.read(cx).draft && !escape.input.read(cx).is_composing() {
                cx.stop_propagation();
                escape.discard(window, cx);
            }
        })
        .child(input.clone());

    if field.steppers {
        let group = Group::new("zx-number-field-steppers", window, cx);
        let corner = (radius - inset).max(0.);
        let buttons = [
            (-1., "Decrease", Glyph::Minus),
            (1., "Increase", Glyph::Plus),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, (direction, name, icon))| {
            let state = number.read(cx);
            let off = config.locked || config.at_bound(state.value, direction);
            let down = state.pressed == Some(index) && !off;
            let over = state.hovered[index] && !off && !touch;
            let button = stepper(
                &handles, index, direction, name, icon, off, down, over, side, corner, window, cx,
            );
            group.item(index, button).disabled(off)
        })
        .collect::<Vec<_>>();
        frame = frame.child(
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right(px(inset - 1.))
                .flex()
                .items_center()
                .child(
                    group
                        .container()
                        .highlight(Highlight::new().radius(px(corner)))
                        .flex()
                        .children(buttons),
                ),
        );
    }

    let scrub = field.scrub_label.map(|text| {
        scrub_area(
            text,
            &handles,
            config.locked,
            field.pixels_per_step,
            focus_input,
            zx,
            window,
            cx,
        )
    });

    let mut root = div()
        .id(field.id)
        .test_support()
        .debug_selector(|| "zx-number-field".into())
        .flex()
        .flex_col()
        .gap(px(4.))
        .w_full()
        .min_w_0()
        .children(scrub)
        .child(frame);
    root.style().refine(&field.style);
    root
}

#[allow(clippy::too_many_arguments)]
fn stepper(
    handles: &Handles,
    index: usize,
    direction: f64,
    name: &'static str,
    icon: Glyph,
    off: bool,
    down: bool,
    over: bool,
    side: f32,
    radius: f32,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let colors = cx.zx().colors();
    let text = color(if over {
        colors.foreground
    } else {
        colors.muted_foreground
    });
    let fill = if down {
        color(colors.active)
    } else {
        color_alpha(colors.active, 0.)
    };
    let text = ease((name, 0usize), text, Tier::Fast, window, cx);
    let fill = ease((name, 1usize), fill, Tier::Fast, window, cx);
    let number = handles.number.clone();
    let press = handles.clone();
    let click = handles.clone();
    let release = handles.clone();
    let release_out = handles.clone();

    div()
        .id(name)
        .test_support()
        .debug_selector(move || format!("zx-number-field-{name}"))
        .role(Role::Button)
        .aria_label(name)
        .flex()
        .items_center()
        .justify_center()
        .size(px(side))
        .rounded(px(radius))
        .bg(fill)
        .text_color(text)
        .child(glyph(icon))
        // 按下后按钮可能因到达边界变成禁用,松开照样要收到。
        .on_mouse_up(MouseButton::Left, move |_, _, cx| release.release(cx))
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| release_out.release(cx))
        .when(off, |button| button.opacity(0.5))
        .when(!off, |button| {
            button
                .cursor_pointer()
                .on_hover(move |over, _, cx| {
                    number.update(cx, |number, cx| {
                        number.hovered[index] = *over;
                        cx.notify();
                    })
                })
                .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    let amount = Amount::from_modifiers(event.modifiers);
                    press.press(index, direction, amount, window, cx);
                })
                // 鼠标点击在按下时已经走过一步;这里只处理辅助技术触发的点击。
                .on_click(move |event: &ClickEvent, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        click.step(direction, Amount::Normal, 1, window, cx);
                    }
                })
        })
        .a11y_disabled(off)
}

#[allow(clippy::too_many_arguments)]
fn scrub_area(
    text: SharedString,
    handles: &Handles,
    locked: bool,
    pixels_per_step: f32,
    focus_input: Rc<impl Fn(&mut Window, &mut App) + 'static>,
    zx: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = handles.number.read(cx);
    let scrubbing = state.scrub.is_some();
    let lit = !locked && (scrubbing || (state.scrub_hovered && !window.last_input_was_touch()));
    let colors = cx.zx().colors();
    let text_color = color(if lit {
        colors.foreground
    } else {
        colors.muted_foreground
    });
    let text_color = ease("zx-number-field-scrub", text_color, Tier::Fast, window, cx);
    let number = handles.number.clone();
    let press = handles.clone();
    let drag = handles.clone();
    let click = handles.number.clone();

    div()
        .id("zx-number-field-scrub")
        .test_support()
        .debug_selector(|| "zx-number-field-scrub".into())
        .relative()
        .self_start()
        .max_w_full()
        .zx_text(TextRole::Body, zx)
        .text_color(text_color)
        // 看不见的粗体占住宽度,拖动时变粗不挪任何东西。
        .child(
            div()
                .invisible()
                .zx_weight(Weight::Semibold)
                .child(text.clone()),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .whitespace_nowrap()
                .zx_weight(if scrubbing {
                    Weight::Semibold
                } else {
                    Weight::Normal
                })
                .child(text),
        )
        .on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window, cx| {
            window.prevent_default();
            if !locked {
                press.commit(window, cx);
            }
            press.number.update(cx, |number, cx| {
                number.swallow_click = false;
                number.scrub = (!locked).then_some(Scrub {
                    x: event.position.x,
                    travelled: 0.,
                    stepped: false,
                });
                cx.notify();
            });
        })
        .on_click(move |_, window, cx| {
            if !click.update(cx, |number, _| std::mem::take(&mut number.swallow_click)) {
                focus_input(window, cx);
            }
        })
        .when(locked, |area| area.opacity(0.5))
        .when(!locked, |area| {
            area.cursor(CursorStyle::ResizeLeftRight)
                .on_hover(move |over, _, cx| {
                    number.update(cx, |number, cx| {
                        number.scrub_hovered = *over;
                        cx.notify();
                    })
                })
        })
        // 拖动时指针会离开标签,移动和松开要在整个窗口上听。
        .child(
            canvas(
                |_, _, _| {},
                move |_, _, window, _| {
                    let moving = drag.clone();
                    window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                        if phase == DispatchPhase::Capture {
                            moving.scrub_to(event, pixels_per_step, window, cx);
                        }
                    });
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                        // 捕获阶段先于标签自己的点击。
                        if phase == DispatchPhase::Capture {
                            drag.end_scrub(cx);
                        }
                    });
                },
            )
            .absolute()
            .size_0(),
        )
        .into_any_element()
}
