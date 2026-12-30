//! 数值框。手感记录见 `components/number-field/craft.md`。
//!
//! 值是 `number | null`,格式化与解析按 en-US。文字编辑是框架原生输入框的;草稿提交、
//! 网格步进、长按连发和拖标签改值在这里。

use std::time::Duration;

use nsh_core::element::desktop::current_window;
use nsh_core::element::{
    JsHost, JsIn, JsKind, JsOwned, Owner, PropError, Spawned, Style, TsTypes, input as editor,
    layout_rtl, on_key_with, set_interval, set_timeout,
};
use nsh_core::keymap::When;
use nsh_core::prelude::*;
use nsh_core::{AccessibilityActionDef, AccessibilityValue};

use crate::field::{FieldControl, field_control};
use crate::glyphs::{Glyph, glyph};
use crate::input::{
    DIMMED, TextValue, boxed, decimals, editor_text, fill_width, inline_padding, round_to,
    step_geometry,
};
use crate::primitives::{
    Highlight, Item, Scrub, ScrubPhase, color_transition, group, highlight, scrub,
};
use crate::theme::{Size, color, current_size, palette, radii, radius, scope_size, sizes};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

const HOLD_DELAY: Duration = Duration::from_millis(400);
const HOLD_INTERVAL: Duration = Duration::from_millis(60);
/// 拖标签时每走一步的位移。
const PIXELS_PER_STEP: f32 = 4.0;
/// 指针横向移动超过它才算拖动,竖向滑动仍滚页面。
const SCRUB_SLOP: f32 = 4.0;
/// 根节点各部分的间距。
const STACK: f32 = 4.0;

/// 数值框的值:没传(非受控)、空、或一个数。TSX 里是 `number | null`。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum NumberValue {
    #[default]
    Unset,
    Empty,
    Number(f64),
}

impl From<f64> for NumberValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<Option<f64>> for NumberValue {
    fn from(value: Option<f64>) -> Self {
        value.map_or(Self::Empty, Self::Number)
    }
}

impl JsValue for NumberValue {
    fn ts_type(_types: &mut TsTypes) -> String {
        "number | null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        match value.kind() {
            JsKind::Undefined => Ok(Self::Unset),
            JsKind::Null => Ok(Self::Empty),
            _ => match value.as_number() {
                Some(number) => Ok(Self::Number(number)),
                None => Err(value.expected("a number or null")),
            },
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            Self::Number(number) => number.to_js(host),
            Self::Unset | Self::Empty => Ok(JsOwned::new(host, host.null())),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum NumberStyle {
    #[default]
    Decimal,
    Currency,
    Percent,
    Unit,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum UnitDisplay {
    #[default]
    Short,
    Narrow,
    Long,
}

/// The `Intl.NumberFormat` options that are supported, in en-US.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct NumberFieldFormat {
    /// decimal, currency, percent or unit.
    pub style: Option<NumberStyle>,
    /// ISO currency code, such as `USD`.
    pub currency: Option<SharedString>,
    /// Unit name, such as `millisecond`.
    pub unit: Option<SharedString>,
    /// short, narrow or long unit names.
    pub unit_display: Option<UnitDisplay>,
    /// Fraction digits always shown.
    pub minimum_fraction_digits: Option<u32>,
    /// Most fraction digits kept.
    pub maximum_fraction_digits: Option<u32>,
    /// Thousands separators, on by default.
    pub use_grouping: Option<bool>,
}

fn style_of(format: Option<&NumberFieldFormat>) -> NumberStyle {
    format.and_then(|f| f.style).unwrap_or_default()
}

/// 最少与最多的小数位。
fn fraction_digits(format: Option<&NumberFieldFormat>) -> (usize, usize) {
    let (min, max) = match style_of(format) {
        NumberStyle::Currency => {
            let currency = format.and_then(|f| f.currency.as_deref());
            let places = if matches!(currency, Some("JPY" | "KRW")) {
                0
            } else {
                2
            };
            (places, places)
        }
        NumberStyle::Percent => (0, 0),
        NumberStyle::Decimal | NumberStyle::Unit => (0, 3),
    };
    let asked_min = format.and_then(|f| f.minimum_fraction_digits);
    let asked_max = format.and_then(|f| f.maximum_fraction_digits);
    let max = asked_max.map_or_else(
        || max.max(asked_min.map_or(0, |n| n as usize)),
        |n| (n as usize).min(12),
    );
    let min = asked_min.map_or(min, |n| n as usize).min(max);
    (min, max)
}

/// 单位的 short、narrow、long 写法;`true` 表示 short 写法复数加 s。
fn unit_names(unit: &str) -> Option<(&'static str, &'static str, &'static str, bool)> {
    Some(match unit {
        "millisecond" => ("ms", "ms", "millisecond", false),
        "second" => ("sec", "s", "second", false),
        "minute" => ("min", "m", "minute", false),
        "hour" => ("hr", "h", "hour", false),
        "day" => ("day", "d", "day", true),
        "week" => ("wk", "w", "week", true),
        "month" => ("mth", "m", "month", true),
        "year" => ("yr", "y", "year", true),
        "percent" => ("%", "%", "percent", false),
        "celsius" => ("°C", "°C", "degree Celsius", false),
        "fahrenheit" => ("°F", "°F", "degree Fahrenheit", false),
        "meter" => ("m", "m", "meter", false),
        "centimeter" => ("cm", "cm", "centimeter", false),
        "millimeter" => ("mm", "mm", "millimeter", false),
        "kilometer" => ("km", "km", "kilometer", false),
        "gram" => ("g", "g", "gram", false),
        "kilogram" => ("kg", "kg", "kilogram", false),
        "byte" => ("byte", "B", "byte", false),
        "kilobyte" => ("kB", "kB", "kilobyte", false),
        "megabyte" => ("MB", "MB", "megabyte", false),
        "gigabyte" => ("GB", "GB", "gigabyte", false),
        _ => return None,
    })
}

/// 数字部分:固定小数位、去掉多余的零、按千分位分组。返回是否为负。
fn digits(value: f64, min: usize, max: usize, grouping: bool) -> (bool, String) {
    let fixed = format!("{:.max$}", value.abs());
    let (whole, fraction) = fixed.split_once('.').unwrap_or((&fixed, ""));
    let mut kept = fraction.len();
    while kept > min && fraction.as_bytes()[kept - 1] == b'0' {
        kept -= 1;
    }
    let mut out = String::with_capacity(fixed.len() + whole.len() / 3);
    for (at, digit) in whole.chars().enumerate() {
        if grouping && at > 0 && (whole.len() - at) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if kept > 0 {
        out.push('.');
        out.push_str(&fraction[..kept]);
    }
    let negative = value < 0.0 && fixed.bytes().any(|b| matches!(b, b'1'..=b'9'));
    (negative, out)
}

/// 同 `Intl.NumberFormat("en-US", format)`;空值是空串。
pub(crate) fn format_number(value: Option<f64>, format: Option<&NumberFieldFormat>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    let style = style_of(format);
    let value = if style == NumberStyle::Percent {
        value * 100.0
    } else {
        value
    };
    let (min, max) = fraction_digits(format);
    let grouping = format.and_then(|f| f.use_grouping).unwrap_or(true);
    let (negative, number) = digits(value, min, max, grouping);
    let sign = if negative { "-" } else { "" };
    match style {
        NumberStyle::Decimal => format!("{sign}{number}"),
        NumberStyle::Percent => format!("{sign}{number}%"),
        NumberStyle::Currency => {
            let code = format.and_then(|f| f.currency.as_deref()).unwrap_or("USD");
            let symbol = match code {
                "USD" => "$",
                "EUR" => "€",
                "GBP" => "£",
                "JPY" => "¥",
                "CNY" => "CN¥",
                _ => return format!("{sign}{code}\u{a0}{number}"),
            };
            format!("{sign}{symbol}{number}")
        }
        NumberStyle::Unit => {
            let unit = format.and_then(|f| f.unit.as_deref()).unwrap_or_default();
            let Some((short, narrow, long, plural)) = unit_names(unit) else {
                return format!("{sign}{number}");
            };
            let tight = matches!(unit, "percent" | "celsius" | "fahrenheit");
            let one = number == "1";
            match format.and_then(|f| f.unit_display).unwrap_or_default() {
                UnitDisplay::Narrow => format!("{sign}{number}{narrow}"),
                UnitDisplay::Long => {
                    // 温度的复数在 degree 上
                    let name = match (one, long.strip_prefix("degree ")) {
                        (true, _) => long.to_owned(),
                        (false, Some(scale)) => format!("degrees {scale}"),
                        (false, None) => format!("{long}s"),
                    };
                    format!("{sign}{number} {name}")
                }
                UnitDisplay::Short => {
                    let gap = if tight { "" } else { " " };
                    let s = if plural && !one { "s" } else { "" };
                    format!("{sign}{number}{gap}{short}{s}")
                }
            }
        }
    }
}

/// 读出数值;空文字是 `Some(None)`,读不懂是 `None`。
pub(crate) fn parse_number(text: &str, percent: bool) -> Option<Option<f64>> {
    let text = text.trim();
    if text.is_empty() {
        return Some(None);
    }
    let negative = text.contains('-') || text.contains('−');
    let rest: String = text
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    let value = rest.parse::<f64>().ok().filter(|v| v.is_finite())?;
    let value = if negative { -value } else { value };
    Some(Some(if percent { value / 100.0 } else { value }))
}

fn clamp(value: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let value = max.map_or(value, |max| value.min(max));
    min.map_or(value, |min| value.max(min))
}

/// 走一步:落到以 `min`(没有则 0)为原点的步长网格上,再限制到范围内。
fn step_on_grid(from: f64, up: bool, amount: f64, min: Option<f64>, max: Option<f64>) -> f64 {
    let base = min.unwrap_or(0.0);
    let at = (from - base) / amount;
    let index = if up {
        (at + 1e-9).floor() + 1.0
    } else {
        (at - 1e-9).ceil() - 1.0
    };
    let next = round_to(base + index * amount, decimals(amount).max(decimals(base)));
    clamp(next, min, max)
}

/// The props of [`NumberField`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldProps {
    /// The controlled value. null means empty.
    #[prop(default)]
    pub value: Prop<NumberValue>,
    /// The starting value when uncontrolled.
    pub default_value: Prop<Option<f64>>,
    /// Lowest value.
    pub min: Prop<Option<f64>>,
    /// Highest value.
    pub max: Prop<Option<f64>>,
    /// One step, 1 by default, 0.01 for percent.
    pub step: Prop<Option<f64>>,
    /// Step with Shift or Page keys, ten steps by default.
    pub large_step: Prop<Option<f64>>,
    /// Step with Alt, a tenth of a step by default.
    pub small_step: Prop<Option<f64>>,
    /// How the value is written while not being edited.
    pub format: Prop<Option<NumberFieldFormat>>,
    /// 36px or 28px tall. Omitted, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Shows the minus and plus buttons.
    #[prop(default = true)]
    pub steppers: Prop<bool>,
    /// Dims the field and ignores input.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The value can be focused and selected but not edited.
    #[prop(default)]
    pub read_only: Prop<bool>,
    /// Marks the value as invalid: red border while not focused.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Hint shown while the field is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// Focuses the field when it appears.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Accessible name when there is no visible label.
    #[prop(default)]
    pub aria_label: Prop<SharedString>,
    /// Id of the input, for a FieldLabel to point at.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// Parts to show; omitted, the field with its buttons.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`NumberField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberFieldEvent {
    /// A committed value: typing is reported on Enter or blur, steps at once.
    ValueChange(NumberValue),
}

/// 一个 [`NumberField`] 给各部件的状态。
#[derive(Clone, Copy)]
struct Number {
    source: Prop<NumberValue>,
    value: Signal<Option<f64>>,
    text: TextValue,
    /// 输入框里是还没提交的草稿。
    dirty: Signal<bool>,
    min: Prop<Option<f64>>,
    max: Prop<Option<f64>>,
    step: Prop<Option<f64>>,
    large_step: Prop<Option<f64>>,
    small_step: Prop<Option<f64>>,
    format: Prop<Option<NumberFieldFormat>>,
    steppers: Prop<bool>,
    disabled: Prop<bool>,
    read_only: Prop<bool>,
    invalid: Prop<bool>,
    placeholder: Prop<SharedString>,
    auto_focus: Prop<bool>,
    aria_label: Prop<SharedString>,
    id: Prop<SharedString>,
    /// 拖动标签给的名称。
    scrub_label: Signal<SharedString>,
    node: ElementRef,
    owner: Stored<Owner>,
    hold: Stored<Option<Spawned<()>>>,
    cx: Scope<NumberFieldEvent>,
}

impl Number {
    fn current() -> Self {
        use_context::<Number>().expect("NumberField 的部件要放在 <NumberField> 里")
    }

    fn locked(self) -> bool {
        self.disabled.get() || self.read_only.get()
    }

    fn percent(self) -> bool {
        style_of(self.format.get_untracked().as_ref()) == NumberStyle::Percent
    }

    /// 显示认定的值,丢掉草稿。
    fn show(self) {
        self.dirty.set(false);
        let value = self.value.get_untracked();
        self.text
            .set(format_number(value, self.format.get_untracked().as_ref()));
    }

    /// 下一步从哪里起:能解析的草稿优先。
    fn base(self) -> Option<f64> {
        if self.dirty.get_untracked()
            && let Some(parsed) = self.text.with(|text| parse_number(text, self.percent()))
        {
            return parsed;
        }
        self.value.get_untracked()
    }

    fn amount(self, large: bool, small: bool) -> f64 {
        let base = self
            .step
            .get_untracked()
            .filter(|step| *step > 0.0)
            .unwrap_or(if self.percent() { 0.01 } else { 1.0 });
        if large {
            self.large_step
                .get_untracked()
                .unwrap_or_else(|| round_to(base * 10.0, decimals(base)))
        } else if small {
            self.small_step
                .get_untracked()
                .unwrap_or_else(|| round_to(base / 10.0, decimals(base) + 1))
        } else {
            base
        }
    }

    /// 提交一个值。受控时父级没接受,显示退回它的值。
    fn emit(self, next: Option<f64>) {
        let changed = next != self.value.get_untracked();
        if self.source.get_untracked() == NumberValue::Unset {
            self.value.set(next);
        }
        if changed {
            self.cx.emit(NumberFieldEvent::ValueChange(next.into()));
        }
        self.show();
    }

    fn step(self, up: bool, large: bool, small: bool) {
        if untracked(|| self.locked()) {
            return;
        }
        let next = step_on_grid(
            self.base().unwrap_or(0.0),
            up,
            self.amount(large, small),
            self.min.get_untracked(),
            self.max.get_untracked(),
        );
        self.emit(Some(next));
    }

    /// Enter 或失焦:解析草稿,读不懂就退回原值。
    fn commit(self) {
        if !self.dirty.get_untracked() {
            return;
        }
        let parsed = self.text.with(|text| parse_number(text, self.percent()));
        match parsed {
            Some(parsed) if !untracked(|| self.locked()) => {
                let format = self.format.get_untracked();
                let places = fraction_digits(format.as_ref()).1
                    + if self.percent() { 2 } else { 0 };
                self.emit(parsed.map(|value| {
                    clamp(
                        round_to(value, places),
                        self.min.get_untracked(),
                        self.max.get_untracked(),
                    )
                }));
            }
            _ => self.show(),
        }
    }

    /// 这个方向的按钮是否不可用。
    fn blocked(self, up: bool) -> bool {
        if self.locked() {
            return true;
        }
        let Some(value) = self.value.get() else {
            return false;
        };
        if up {
            self.max.get().is_some_and(|max| value >= max)
        } else {
            self.min.get().is_some_and(|min| value <= min)
        }
    }

    fn release(self) {
        if let Some(Some(task)) = self.hold.try_with(Option::take) {
            task.cancel();
        }
    }

    /// 走一步,按住超过 [`HOLD_DELAY`] 开始连发。
    fn press(self, up: bool, large: bool, small: bool) {
        self.release();
        self.step(up, large, small);
        let task = self.owner.with(|owner| owner.clone()).run(|| {
            set_timeout(HOLD_DELAY, move || {
                self.step(up, large, small);
                let repeat = self.owner.with(|owner| owner.clone()).run(|| {
                    set_interval(HOLD_INTERVAL, move || self.step(up, large, small))
                });
                self.hold.with(|hold| *hold = Some(repeat));
            })
        });
        self.hold.with(|hold| *hold = Some(task));
    }

    fn accessibility_value(self) -> AccessibilityValue {
        let value = self.value.get();
        let text = format_number(value, self.format.get().as_ref());
        AccessibilityValue {
            min: self.min.get().map(|v| v as f32),
            max: self.max.get().map(|v| v as f32),
            now: value.map(|v| v as f32),
            text: (!text.is_empty()).then(|| text.into()),
            ..AccessibilityValue::default()
        }
    }
}

/// A number input with steppers, formatting and a scrubbable label.
#[component]
pub fn NumberField(props: NumberFieldProps, cx: Scope<NumberFieldEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let start = match props.value.get_untracked() {
        NumberValue::Unset => props.default_value.get_untracked(),
        NumberValue::Empty => None,
        NumberValue::Number(value) => Some(value),
    };
    let number = Number {
        source: props.value,
        value: signal(start),
        text: TextValue::new(
            Prop::default(),
            format_number(start, props.format.get_untracked().as_ref()).into(),
        ),
        dirty: signal(false),
        min: props.min,
        max: props.max,
        step: props.step,
        large_step: props.large_step,
        small_step: props.small_step,
        format: props.format,
        steppers: props.steppers,
        disabled: props.disabled,
        read_only: props.read_only,
        invalid: props.invalid,
        placeholder: props.placeholder,
        auto_focus: props.auto_focus,
        aria_label: props.aria_label,
        id: props.id,
        scrub_label: signal(SharedString::default()),
        node: element_ref(),
        owner: stored(Owner::current()),
        hold: stored(None),
        cx,
    };
    effect(move || {
        let value = match number.source.get() {
            NumberValue::Unset => return,
            NumberValue::Empty => None,
            NumberValue::Number(value) => Some(value),
        };
        untracked(|| {
            number.value.set(value);
            number.show();
        });
    });
    effect(move || {
        number.value.get();
        number.format.get();
        untracked(|| {
            if !number.dirty.get_untracked() {
                number.show();
            }
        });
    });
    cleanup(move || number.release());
    current_window().on_focus_change(move |focused| {
        if !focused {
            number.release();
        }
    });
    provide_context(number);

    let parts = if props.children.get_untracked().is_empty() {
        number_field_group().into_element()
    } else {
        props.children.into_element()
    };
    view().w_full().min_w(px(0.0)).gap(px(STACK)).child(parts)
}

/// The props of [`NumberFieldGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldGroupProps {
    /// The input and buttons; omitted, both are shown.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The row holding the input and the steppers.
#[component]
pub fn NumberFieldGroup(props: NumberFieldGroupProps) -> impl IntoElement {
    let number = Number::current();
    if !props.children.get_untracked().is_empty() {
        return view().relative().w_full().child(props.children).into_element();
    }
    view()
        .relative()
        .w_full()
        .child(number_input_view(number, |_: &KeyEvent| {}))
        .child(when(move || number.steppers.get(), move || steppers(number)))
        .into_element()
}

/// 两个步进按钮,共用一块悬停高亮。
fn steppers(number: Number) -> impl IntoElement {
    let group = group();
    let highlight: Highlight = highlight(group.clone());
    let cluster = view()
        .absolute()
        .top(px(0.0))
        .bottom(px(0.0))
        .flex_row()
        .items_center()
        .pointer_events(move || {
            if number.disabled.get() {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .opacity(move || if number.disabled.get() { DIMMED } else { 1.0 })
        .state_inline_style(move || {
            let inset = px(step_geometry(current_size()).1);
            let style = nsh_core::element::StyleRefinement::default();
            Style::from(if layout_rtl() {
                style.left(inset)
            } else {
                style.right(inset)
            })
        });
    let item = |index: usize, up: bool| {
        group.item(index, move || number.blocked(up), || false)
    };
    highlight
        .attach(cluster, |_| {})
        .child(
            highlight
                .follower_view()
                .bg(color(|p| p.hover))
                .rounded(stepper_radius()),
        )
        .child(stepper(number, false, Some(item(0, false)), None))
        .child(stepper(number, true, Some(item(1, true)), None))
}

fn stepper_radius() -> impl Fn() -> AbsoluteLength + Copy + 'static {
    move || px((radii().control - step_geometry(current_size()).1).max(0.0)).into()
}

fn stepper(
    number: Number,
    up: bool,
    item: Option<Item>,
    children: Option<Prop<Children>>,
) -> impl IntoElement {
    let hovered = signal(false);
    let pressed = signal(false);
    let own_hover = item.is_none();
    let side = move || -> Length { px(step_geometry(current_size()).0).into() };
    let custom = children.filter(|children| !children.get_untracked().is_empty());
    let button = view()
        .role(AccessibilityRole::Button)
        .focusable(false)
        .disabled(move || number.blocked(up))
        .optional_label(Some(SharedString::from(if up {
            "Increase"
        } else {
            "Decrease"
        })))
        .on_press_down(move |event: &PressEvent| {
            pressed.set(true);
            number.press(up, event.modifiers.shift, event.modifiers.alt);
        })
        .on_press_up(move |_: &PressEvent| {
            pressed.set(false);
            number.release();
        })
        // 指针的按下已经走过一步,这里只处理辅助技术
        .on_press(move |event: &PressEvent| {
            if event.clicks == 0 {
                number.step(up, false, false);
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .items_center()
        .justify_center()
        .w(side)
        .h(side)
        .rounded(stepper_radius())
        .cursor(Cursor::Pointer)
        .opacity(move || {
            if number.blocked(up) && !number.disabled.get() {
                DIMMED
            } else {
                1.0
            }
        })
        .pointer_events(move || {
            if number.blocked(up) {
                PointerEvents::None
            } else {
                PointerEvents::Auto
            }
        })
        .bg(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if pressed.get() {
                palette.active
            } else if own_hover && hovered.get() {
                palette.hover
            } else {
                0
            })
            .into()
        })
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if hovered.get() && !number.blocked(up) {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        });
    let button = color_transition(button);
    let button = match item {
        Some(item) => item.attach(button),
        None => button,
    };
    button.child(match custom {
        Some(children) => children.into_element(),
        None => view()
            .accessibility_elements_hidden(true)
            .child(dynamic(move || {
                glyph(if up { Glyph::Plus } else { Glyph::Minus })
            }))
            .into_element(),
    })
}

/// The props of [`NumberFieldDecrement`] and [`NumberFieldIncrement`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldStepperProps {
    /// Replaces the icon.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The minus button.
#[component]
pub fn NumberFieldDecrement(props: NumberFieldStepperProps) -> impl IntoElement {
    stepper(Number::current(), false, None, Some(props.children))
}

/// The plus button.
#[component]
pub fn NumberFieldIncrement(props: NumberFieldStepperProps) -> impl IntoElement {
    stepper(Number::current(), true, None, Some(props.children))
}

/// The props of [`NumberFieldInput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldInputProps {}

/// A key press, with the names of the web's `KeyboardEvent`.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct NumberFieldKey {
    /// The logical key, such as `Enter` or `ArrowUp`.
    pub key: SharedString,
    /// Shift was held.
    pub shift_key: bool,
    /// Alt (Option) was held.
    pub alt_key: bool,
    /// Control was held.
    pub ctrl_key: bool,
    /// Command (Super) was held.
    pub meta_key: bool,
}

/// The events of a [`NumberFieldInput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NumberFieldInputEvent {
    /// A key went down in the input. The built-in handling still runs.
    #[args(event)]
    KeyDown(NumberFieldKey),
}

/// The text input of a [`NumberField`].
#[component]
pub fn NumberFieldInput(
    _props: NumberFieldInputProps,
    cx: Scope<NumberFieldInputEvent>,
) -> impl IntoElement {
    number_input_view(Number::current(), move |event: &KeyEvent| {
        cx.emit(NumberFieldInputEvent::KeyDown(NumberFieldKey {
            key: event.key.clone(),
            shift_key: event.modifiers.shift,
            alt_key: event.modifiers.alt,
            ctrl_key: event.modifiers.ctrl,
            meta_key: event.modifiers.cmd,
        }))
    })
}

fn number_input_view(
    number: Number,
    on_key: impl Fn(&KeyEvent) + 'static,
) -> impl IntoElement {
    let node = number.node;
    let control: FieldControl = field_control(
        move || number.id.get(),
        move || {
            if !number.disabled.get_untracked() {
                node.focus();
            }
        },
    );
    let field = number
        .text
        .bind(editor_text(editor()))
        .element_ref(&node)
        .role(AccessibilityRole::Spinbutton)
        .keyboard_type(move || {
            let format = number.format.get();
            match number.min.get() {
                Some(min) if min >= 0.0 => {
                    let whole = number.step.get().is_none_or(|step| step.fract() == 0.0)
                        && style_of(format.as_ref()) != NumberStyle::Percent
                        && format
                            .is_none_or(|f| f.maximum_fraction_digits.is_none_or(|n| n == 0));
                    if whole {
                        KeyboardType::Number
                    } else {
                        KeyboardType::Decimal
                    }
                }
                // 要能输负号
                _ => KeyboardType::NumbersAndPunctuation,
            }
        })
        .auto_correct(false)
        .auto_capitalize(AutoCapitalize::None)
        .placeholder(move || number.placeholder.get().to_string())
        .auto_focus(move || number.auto_focus.get())
        .submit_behavior(SubmitBehavior::Submit)
        .readonly(move || number.locked())
        .disabled(move || number.disabled.get())
        .optional_label(move || {
            let own = number.aria_label.get();
            let own = if own.is_empty() {
                number.scrub_label.get()
            } else {
                own
            };
            control.name(own)
        })
        .optional_accessibility_description(move || control.description())
        .accessibility_state(move || AccessibilityState {
            invalid: number.invalid.get(),
            ..AccessibilityState::default()
        })
        .accessibility_value(move || Some(number.accessibility_value()))
        .accessibility_actions(vec![action("increment"), action("decrement")])
        .on_accessibility_action(move |name: &str| match name {
            "increment" => number.step(true, false, false),
            "decrement" => number.step(false, false, false),
            _ => {}
        })
        .on_change(move |text: &str| {
            if untracked(|| number.locked()) {
                number.text.reject(text);
            } else {
                number.dirty.set(true);
                number.text.edit(text, |_| {});
            }
        })
        .on_submit(move |_: &str| number.commit())
        .on_key_down(on_key);
    let (field, focused) = boxed(
        field,
        move || number.invalid.get(),
        move || number.disabled.get(),
    );
    bind_keys(number, focused);

    let end = move || {
        if number.steppers.get() {
            let (side, inset) = step_geometry(current_size());
            inset + 2.0 * side + sizes(None).gap
        } else {
            sizes(None).pad_control
        }
    };
    let field = field
        .h(move || -> Length { px(sizes(None).control).into() })
        .min_w(px(0.0))
        .rounded(radius(|r| r.control))
        .tabular_nums();
    fill_width(
        inline_padding(field, || sizes(None).pad_control, end),
        control,
    )
}

fn action(name: &str) -> AccessibilityActionDef {
    AccessibilityActionDef {
        name: name.into(),
        label: None,
    }
}

/// 聚焦时的步进键。输入框自己会用方向键移动光标,这里抢过来。
fn bind_keys(number: Number, focused: Signal<bool>) {
    let had_focus = stored(false);
    effect(move || {
        let now = focused.get();
        let had = had_focus.with(|had| std::mem::replace(had, now));
        if had && !now {
            untracked(|| number.commit());
        }
    });
    effect(move || {
        if !focused.get() || number.disabled.get() {
            return;
        }
        let bind = |key: &str, run: Box<dyn Fn()>| {
            on_key_with(
                key,
                KeyOptions {
                    when: When::Always,
                    repeat: true,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| run(),
            );
        };
        // 没有草稿时 Escape 放行,让外层关闭
        if number.dirty.get() {
            bind("escape", Box::new(move || number.show()));
        }
        if number.read_only.get() {
            return;
        }
        for (key, up, large, small) in [
            ("up", true, false, false),
            ("down", false, false, false),
            ("shift+up", true, true, false),
            ("shift+down", false, true, false),
            ("alt+up", true, false, true),
            ("alt+down", false, false, true),
            ("shift+alt+up", true, true, false),
            ("shift+alt+down", false, true, false),
            ("pageup", true, true, false),
            ("pagedown", false, true, false),
        ] {
            bind(key, Box::new(move || number.step(up, large, small)));
        }
        if number.min.get().is_some() {
            bind(
                "home",
                Box::new(move || number.emit(number.min.get_untracked())),
            );
        }
        if number.max.get().is_some() {
            bind(
                "end",
                Box::new(move || number.emit(number.max.get_untracked())),
            );
        }
    });
}

/// The props of [`NumberFieldScrubArea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct NumberFieldScrubAreaProps {
    /// Horizontal travel for one step.
    #[prop(default = PIXELS_PER_STEP as f64)]
    pub pixels_per_step: Prop<f64>,
    /// Label text, also the input's accessible name.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// A label that changes the value when dragged sideways.
#[component]
pub fn NumberFieldScrubArea(props: NumberFieldScrubAreaProps) -> impl IntoElement {
    let number = Number::current();
    effect(move || {
        let label = props.children.get();
        untracked(|| number.scrub_label.set(label));
    });
    // 这次按下已经算过的步数,和有没有走过步
    let walked = stored((0_i64, false));
    let scrubbing = signal(false);
    let hovered = signal(false);
    let locked = move || number.locked();
    let dragged = move |event: Scrub| match event.phase {
        ScrubPhase::Down => {
            walked.with(|walked| *walked = (0, false));
            number.commit();
        }
        ScrubPhase::Move | ScrubPhase::Up => {
            let size = (props.pixels_per_step.get_untracked() as f32).max(1.0);
            let target = (event.dx / size).trunc() as i64;
            let steps = walked.with(|walked| {
                let steps = target - walked.0;
                walked.0 = target;
                walked.1 |= steps != 0;
                steps
            });
            for _ in 0..steps.unsigned_abs() {
                number.step(steps > 0, event.modifiers.shift, event.modifiers.alt);
            }
            scrubbing.set(event.phase == ScrubPhase::Move && walked.with(|walked| walked.1));
        }
        ScrubPhase::Cancel => scrubbing.set(false),
    };
    let words = move |weight: Weight| {
        typed(text(move || props.children.get()), TextRole::Body, weight)
            .col_start(1)
            .row_start(1)
            .select_none()
    };
    let area = color_transition(view())
        .grid()
        .self_start()
        .max_w_full()
        .cursor(Cursor::EwResize)
        .state_inline_style(move || {
            Style::from(nsh_core::element::StyleRefinement::default().cursor(if locked() {
                Cursor::Default
            } else {
                Cursor::EwResize
            }))
        })
        .opacity(move || if locked() { DIMMED } else { 1.0 })
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if !locked() && (hovered.get() || scrubbing.get()) {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        // 拖过的一次不算点击
        .on_press(move |_: &PressEvent| {
            if !walked.with(|walked| walked.1) && !number.disabled.get_untracked() {
                number.node.focus();
            }
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        // 按半粗体占宽,拖动时加粗不挪动下面的字段
        .child(
            words(Weight::SEMIBOLD)
                .invisible()
                .accessibility_elements_hidden(true),
        )
        .child(dynamic(move || {
            words(if scrubbing.get() {
                Weight::SEMIBOLD
            } else {
                Weight::NORMAL
            })
        }));
    scrub(area, Some(SCRUB_SLOP), move || untracked(locked), dragged)
}
