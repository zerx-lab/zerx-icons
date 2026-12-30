//! ColorPicker:内嵌面板、触发器加弹层两种形态,手感记录见
//! `components/color-picker/craft.md`。换算在 [`crate::color`],色彩方块、输入行和色板在
//! 子模块;两条滑轨是 [`Slider`](crate::slider::Slider) 的紧凑版,格式菜单是
//! [`DropdownMenu`](crate::dropdown::DropdownMenu) 的弹层。

use std::rc::Rc;

use nsh_base::SliderValue;
use nsh_core::TransformKind;
use nsh_core::canvas::CanvasGradient;
use nsh_core::element::layout_rtl;
use nsh_core::prelude::*;

use crate::color::{
    ColorFormat, ColorModel, ColorState, ColorSwatchItem, DEFAULT_COLOR, ParsedColor, hex_text, hsv_to_rgb, parse_color, parsed_color, pick_color, rgb255,
};
use crate::dropdown::dropdown_content;
use crate::glyphs::{Glyph, glyph_with};
use crate::menu::{Menu, PlainRows, menu_item};
use crate::popover::{Popover, popover};
use crate::primitives::{Tier, color_transition, group, highlight, travel};
use crate::slider::{RailSkin, slider};
use crate::theme::{
    RadiusStyle, Size, box_shadows, color, config, current_size, palette, radius, raise_surface, scope_size,
    sizes, surface_level,
};
use crate::tokens::FontWeight as Weight;
use crate::typography::{SANS, TextRole, typed};

mod fields;
mod square;
mod swatch;
#[cfg(test)]
mod tests;

pub use swatch::{
    ColorSwatch, ColorSwatchEvent, ColorSwatchProps, ColorTile, ColorTileProps, color_swatch,
    color_tile,
};

/// 面板宽与内边距;内容宽由它们得出。
const WIDTH: f32 = 280.0;
const PAD: f32 = 12.0;
const CONTENT: f32 = WIDTH - 2.0 * PAD;
/// 滑轨两端各缩 1px。
const RAIL_WIDTH: f32 = CONTENT - 2.0;
const RAIL_HEIGHT: f32 = 18.0;
/// 格式菜单与取色器各占一列。
const COLUMN: f32 = (CONTENT - 8.0) / 2.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ColorPickerSize {
    #[default]
    Default,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TriggerLabelPosition {
    #[default]
    Left,
    Right,
}

/// sharp 时为直角,否则取给定值(pill 另给一个)。
fn corner(rounded: f32, pill: f32) -> f32 {
    match config().radius {
        RadiusStyle::Sharp => 0.0,
        RadiusStyle::Pill => pill,
        RadiusStyle::Rounded => rounded,
    }
}

/// 面板与弹层的圆角。
fn panel_radius() -> Length {
    px(corner(12.0, 24.0).max(1.0)).into()
}

fn rgba_of(packed: u32) -> AdaptiveColor {
    rgba(packed).into()
}

/// 一个取色器的状态句柄。
#[derive(Clone, Copy)]
struct Picker {
    model: Signal<ColorModel>,
    state: Memo<ColorState>,
    format: Memo<ColorFormat>,
    own_format: Signal<ColorFormat>,
    controlled_format: Prop<Option<ColorFormat>>,
    on_value: Stored<Rc<dyn Fn(SharedString, ParsedColor)>>,
    on_format: Stored<Rc<dyn Fn(ColorFormat)>>,
}

impl Picker {
    fn new(
        value: Prop<Option<SharedString>>,
        default_value: Prop<SharedString>,
        format: Prop<Option<ColorFormat>>,
        default_format: Prop<ColorFormat>,
        on_value: Rc<dyn Fn(SharedString, ParsedColor)>,
        on_format: Rc<dyn Fn(ColorFormat)>,
    ) -> Self {
        let initial = value.get_untracked();
        let mut first = ColorModel::new(
            initial
                .as_deref()
                .unwrap_or(&default_value.get_untracked()),
        );
        if let Some(initial) = &initial {
            first.sync(initial);
        }
        let model = signal(first);
        effect(move || {
            if let Some(value) = value.get() {
                let mut next = model.get_untracked();
                next.sync(&value);
                if next != model.get_untracked() {
                    model.set(next);
                }
            }
        });
        let own_format = signal(default_format.get_untracked());
        Picker {
            model,
            state: computed(move || model.with(|model| model.state)),
            format: computed(move || format.get().unwrap_or_else(|| own_format.get())),
            own_format,
            controlled_format: format,
            on_value: stored(on_value),
            on_format: stored(on_format),
        }
    }

    /// 事件处理里读的最新状态。
    fn current(self) -> ColorState {
        self.model.with_untracked(|model| model.state)
    }

    fn change_as(self, next: ColorState, format: ColorFormat) {
        let mut model = self.model.get_untracked();
        let value = model.change(next, format);
        self.model.set(model);
        let emit = self.on_value.get();
        emit(value.into(), parsed_color(next));
    }

    fn change(self, next: ColorState) {
        self.change_as(next, self.format.get_untracked());
    }

    /// 整色写入:色板、取色器、HEX 字段。
    fn pick(self, input: &str) {
        if let Some(next) = pick_color(self.current().color, input) {
            self.change(next);
        }
    }

    fn select_format(self, next: ColorFormat) {
        if self.format.get_untracked() != next {
            if self.controlled_format.get_untracked().is_none() {
                self.own_format.set(next);
            }
            self.on_format.get()(next);
        }
        // 颜色没变,按新格式再回调一次,让存字符串的一方保持同步。
        self.change_as(self.current(), next);
    }

    fn rgb(self) -> [u8; 3] {
        rgb255(self.state.get().color)
    }
}

/// 面板里与颜色无关的选项。
#[derive(Clone, Copy)]
struct PanelOptions {
    swatches: Prop<Option<Vec<ColorSwatchItem>>>,
    hide_eyedropper: Prop<bool>,
    format_open: Prop<Option<bool>>,
    default_format_open: bool,
}

/// `square` 是弹层打开时落焦的元素。
fn panel(
    picker: Picker,
    options: PanelOptions,
    square: ElementRef,
    in_popover: bool,
) -> impl IntoElement {
    // 嵌在页面里时面板自己抬到 3 级以上,里面的弹层在它之上;弹层里已经抬过。
    let lift = 3_u8.saturating_sub(surface_level());
    let level = (!in_popover).then(|| raise_surface(move || lift));
    let chrome = level.map(|level| {
        let background = view()
            .absolute()
            .inset(px(0.0))
            .pointer_events(PointerEvents::None)
            .rounded(panel_radius)
            .bg(move || rgba_of(palette().surface(level.get())));
        (
            background,
            // `shadow` 不能绑定闭包,换主题时重建阴影层
            dynamic(|| {
                view()
                    .absolute()
                    .inset(px(0.0))
                    .pointer_events(PointerEvents::None)
                    .rounded(panel_radius)
                    .shadow(box_shadows(palette().shadow(1)))
            }),
        )
    });
    let (background, shadow) = match chrome {
        Some((background, shadow)) => (Some(background), Some(shadow)),
        None => (None, None),
    };

    let rails = view()
        .flex_col()
        .child(rail(picker, false))
        // 两条滑轨之间不隔面板间距,第二条再上移 1px
        .child(view().mt(px(-1.0)).child(rail(picker, true)));
    let row = view()
        .flex_row()
        .gap(px(8.0))
        .child(format_menu(picker, options))
        .child(when(
            move || can_pick_screen_color() && !options.hide_eyedropper.get(),
            move || eyedropper(picker),
        ));
    let swatches = dynamic(move || {
        options
            .swatches
            .get()
            .filter(|items| !items.is_empty())
            .map(|items| untracked(|| swatch::grid(picker, items)))
    });

    typed(view(), TextRole::Body, Weight::NORMAL)
        .test_id("zx-color-picker")
        .relative()
        .flex_col()
        .flex_shrink_0()
        .gap(px(8.0))
        .w(px(WIDTH))
        .p(px(PAD))
        .rounded(panel_radius)
        .font_family(SANS.family)
        .tabular_nums()
        .text_color(color(|p| p.foreground))
        .child(background)
        .child(shadow)
        .child(square::square(picker, square))
        .child(rails)
        .child(row)
        .child(fields::fields(picker))
        .child(swatches)
}

/// 8px 棋盘格,铺满 `w`×`h`(由调用方先裁圆角)。
fn checkerboard(painter: Painter, w: f32, h: f32) -> Painter {
    const CELL: f32 = 4.0;
    let p = palette();
    let mut painter = painter
        .fill_style(rgba(p.checker_b))
        .fill_rect(px(0.0), px(0.0), px(w), px(h))
        .fill_style(rgba(p.checker_a));
    let (columns, rows) = ((w / CELL).ceil() as u32, (h / CELL).ceil() as u32);
    for row in 0..rows {
        for column in ((row + 1) % 2..columns).step_by(2) {
            let (x, y) = (column as f32 * CELL, row as f32 * CELL);
            painter = painter.fill_rect(px(x), px(y), px(CELL.min(w - x)), px(CELL.min(h - y)));
        }
    }
    painter
}

fn area(w: f32, h: f32) -> Bounds<Points> {
    Bounds::new(point(px(0.0), px(0.0)), size(px(w), px(h)))
}

/// 滑轨的底:色相是整圈色相的渐变,透明度是棋盘格上从同色 alpha 0 到不透明。
fn rail_art(picker: Picker, alpha: bool) -> impl IntoElement {
    let art = canvas(move || {
        let (w, h) = (RAIL_WIDTH, RAIL_HEIGHT);
        let (from, to) = if layout_rtl() { (w, 0.0) } else { (0.0, w) };
        let line = CanvasGradient::linear(point(px(from), px(0.0)), point(px(to), px(0.0)));
        let painter = Painter::new()
            .begin_path()
            .round_rect(area(w, h), px(corner(h / 2.0, h / 2.0)))
            .clip();
        let (painter, gradient) = if alpha {
            let [r, g, b] = picker.rgb();
            let solid = u32::from_be_bytes([r, g, b, 0xFF]);
            let gradient = line
                .add_color_stop(Percentage(0.0), rgba(u32::from_be_bytes([r, g, b, 0])))
                .add_color_stop(Percentage(0.98), rgba(solid))
                .add_color_stop(Percentage(1.0), rgba(solid));
            (checkerboard(painter, w, h), gradient)
        } else {
            let gradient = (0..=6).fold(line, |gradient, stop| {
                let hue = hsv_to_rgb(f64::from(stop) * 60.0, 1.0, 1.0);
                let [r, g, b] = [hue.r, hue.g, hue.b].map(|c| (c * 255.0).round() as u8);
                gradient.add_color_stop(
                    Percentage(stop as f32 / 6.0),
                    rgba(u32::from_be_bytes([r, g, b, 0xFF])),
                )
            });
            (painter, gradient)
        };
        painter.fill_style(gradient).fill_rect(px(0.0), px(0.0), px(w), px(h))
    })
    .w(px(RAIL_WIDTH))
    .h(px(RAIL_HEIGHT));
    view()
        .absolute()
        .left(px(1.0))
        .top(px(9.0))
        .pointer_events(PointerEvents::None)
        .child(art)
}

/// 色相轨与透明度轨。
fn rail(picker: Picker, alpha: bool) -> impl IntoElement {
    dynamic(move || {
        provide_context(RailSkin(Rc::new(move || {
            rail_art(picker, alpha).into_element()
        })));
        let hex = move |rgb: [u8; 3]| {
            let [r, g, b] = rgb;
            Some(SharedString::from(format!("#{r:02x}{g:02x}{b:02x}")))
        };
        slider()
            .label(if alpha { "Alpha" } else { "Hue" })
            .size(Size::Compact)
            .min(0.0)
            .max(if alpha { 100.0 } else { 360.0 })
            .step(1.0)
            .hide_fill(Some(true))
            .thumb_color(move || {
                if alpha {
                    hex(picker.rgb())
                } else {
                    let hue = hsv_to_rgb(picker.state.get().color.h, 1.0, 1.0);
                    hex([hue.r, hue.g, hue.b].map(|c| (c * 255.0).round() as u8))
                }
            })
            .thumb_border_color(Some(SharedString::from("#ffffffe6")))
            .value(move || {
                let color = picker.state.get().color;
                Some(SliderValue::Single(if alpha {
                    (color.a * 100.0).round()
                } else {
                    color.h.round()
                }))
            })
            .on_value_change(move |next: &SliderValue| {
                let mut state = picker.current();
                if alpha {
                    state.color.a = next.start() / 100.0;
                } else {
                    state.color.h = next.start();
                    state.ok_hue = None;
                }
                picker.change(state);
            })
    })
}

/// 格式下拉:触发器加四个单选行。
fn format_menu(picker: Picker, options: PanelOptions) -> impl IntoElement {
    dynamic(move || {
        let menu = Menu::new(
            options.format_open,
            options.default_format_open,
            Prop::from(false),
            |_| {},
        );
        let menu = if options.default_format_open {
            menu.quiet()
        } else {
            menu
        };
        provide_context(menu.clone());
        provide_context(PlainRows);
        let rows = ColorFormat::ALL.map(|format| {
            menu_item()
                .value(format.name())
                .label(format.name())
                .checked(move || Some(picker.format.get() == format))
                .on_select(move |_: &()| picker.select_format(format))
        });
        view()
            .child(format_trigger(picker, menu))
            .child(
                dropdown_content()
                    .width(Some(COLUMN))
                    .children(rows),
            )
    })
}

fn format_trigger(picker: Picker, menu: Menu) -> impl IntoElement {
    let node = element_ref();
    menu.set_anchor(node);
    let open = {
        let menu = menu.clone();
        computed(move || menu.is_open())
    };
    let hovered = signal(false);
    let focused = signal(false);
    menu.open_on_arrows(focused, || false);
    let (down, up) = menu.trigger_press(|| false);
    let turn = animated_value(if open.get_untracked() { 180.0 } else { 0.0 });
    effect(move || {
        let to = if open.get() { 180.0 } else { 0.0 };
        untracked(|| travel(&turn, to, Tier::Moderate));
    });
    let strong = move || open.get() || hovered.get();
    color_transition(view())
        .element_ref(&node)
        .flex_row()
        .items_center()
        .justify_between()
        .gap(move || -> Length { px(item_gap()).into() })
        .w(px(COLUMN))
        .h(move || -> Length { px(sizes(None).control).into() })
        .px(move || -> Length {
            px(match current_size() {
                Size::Default => 12.0,
                Size::Compact => 10.0,
            })
            .into()
        })
        .rounded(radius(|r| r.control))
        .cursor(Cursor::Pointer)
        .bg(move || {
            let p = palette();
            rgba_of(if open.get() {
                p.active
            } else if hovered.get() {
                p.hover
            } else {
                0
            })
        })
        .active(|s| s.bg(color(|p| p.active)))
        .text_color(move || {
            let p = palette();
            rgba(if strong() {
                p.foreground
            } else {
                p.muted_foreground
            })
        })
        .focus_visible(|s| {
            s.outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
        })
        .focusable(true)
        .role(AccessibilityRole::Button)
        .label("Color format")
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open.get()),
            has_popup: true,
            ..AccessibilityState::default()
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_focus(move || focused.set(true))
        .on_blur(move || focused.set(false))
        .on_press_down(move |_: &PressEvent| down())
        .on_press(move |_: &PressEvent| up())
        .child(text(move || picker.format.get().name()))
        .child(
            view()
                .accessibility_elements_hidden(true)
                .bind_transform(TransformKind::Rotate, &turn)
                .text_color(color(|p| p.muted_foreground))
                .child(glyph_with(Glyph::ChevronDown, Some(14.0), Some(1.5))),
        )
}

/// 控件内图标与文字的间距。
fn item_gap() -> f32 {
    match current_size() {
        Size::Default => 8.0,
        Size::Compact => 4.0,
    }
}

/// 屏幕取色按钮;只在平台支持时渲染。
fn eyedropper(picker: Picker) -> impl IntoElement {
    let hovered = signal(false);
    let picking = signal(false);
    color_transition(view())
        .flex_row()
        .items_center()
        .justify_center()
        .w(px(COLUMN))
        .h(move || -> Length { px(sizes(None).control).into() })
        .rounded(radius(|r| r.control))
        .cursor(Cursor::Pointer)
        .bg(move || rgba_of(if hovered.get() { palette().hover } else { 0 }))
        .active(|s| s.bg(color(|p| p.active)))
        .text_color(move || {
            let p = palette();
            rgba(if hovered.get() {
                p.foreground
            } else {
                p.muted_foreground
            })
        })
        .focus_visible(|s| {
            s.outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
        })
        .focusable(true)
        .role(AccessibilityRole::Button)
        .label("Pick color from screen")
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move |_: &PressEvent| {
            if picking.get_untracked() {
                return;
            }
            picking.set(true);
            spawn(async move {
                // 用户取消时是 `None`
                let picked = pick_screen_color().await;
                picking.set(false);
                if let Some(picked) = picked {
                    let [r, g, b, _] = u32::from(Rgba::from(picked)).to_be_bytes();
                    picker.pick(&format!("#{r:02x}{g:02x}{b:02x}"));
                }
            });
        })
        .child(dynamic(|| {
            view()
                .accessibility_elements_hidden(true)
                .child(glyph_with(
                    Glyph::Eyedropper,
                    Some(sizes(None).icon),
                    None,
                ))
        }))
}

/// The props of [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerProps {
    /// Controlled color: hex, rgb(), hsl() or oklch().
    pub value: Prop<Option<SharedString>>,
    /// Initial color when uncontrolled.
    #[prop(default = SharedString::from(DEFAULT_COLOR))]
    pub default_value: Prop<SharedString>,
    /// Controlled output format.
    pub format: Prop<Option<ColorFormat>>,
    /// Initial format when uncontrolled.
    #[prop(default)]
    pub default_format: Prop<ColorFormat>,
    /// Preset colors under the fields.
    pub swatches: Prop<Option<Vec<ColorSwatchItem>>>,
    /// Never shows the screen eyedropper.
    #[prop(default)]
    pub hide_eyedropper: Prop<bool>,
    /// Controlled open state of the format menu.
    pub format_open: Prop<Option<bool>>,
    /// Opens the format menu on mount, without taking focus.
    #[prop(default)]
    pub default_format_open: Prop<bool>,
    /// Pins one step of the size ladder.
    pub size: Prop<Option<Size>>,
}

/// The events of a [`ColorPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerEvent {
    /// The color changes: the string in the current format, and every other writing of it.
    #[args(value, parsed)]
    ValueChange(SharedString, ParsedColor),
    /// Another format was picked.
    FormatChange(ColorFormat),
}

/// An inline color picker panel.
#[component]
pub fn ColorPicker(props: ColorPickerProps, cx: Scope<ColorPickerEvent>) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let picker = Picker::new(
        props.value,
        props.default_value,
        props.format,
        props.default_format,
        Rc::new(move |value, parsed| cx.emit(ColorPickerEvent::ValueChange(value, parsed))),
        Rc::new(move |format| cx.emit(ColorPickerEvent::FormatChange(format))),
    );
    panel(
        picker,
        PanelOptions {
            swatches: props.swatches,
            hide_eyedropper: props.hide_eyedropper,
            format_open: props.format_open,
            default_format_open: props.default_format_open.get_untracked(),
        },
        element_ref(),
        false,
    )
}

/// The props of [`ColorPickerPopover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorPickerPopoverProps {
    /// Controlled color: hex, rgb(), hsl() or oklch().
    pub value: Prop<Option<SharedString>>,
    /// Initial color when uncontrolled.
    #[prop(default = SharedString::from(DEFAULT_COLOR))]
    pub default_value: Prop<SharedString>,
    /// Controlled output format.
    pub format: Prop<Option<ColorFormat>>,
    /// Initial format when uncontrolled.
    #[prop(default)]
    pub default_format: Prop<ColorFormat>,
    /// Preset colors under the fields.
    pub swatches: Prop<Option<Vec<ColorSwatchItem>>>,
    /// Never shows the screen eyedropper.
    #[prop(default)]
    pub hide_eyedropper: Prop<bool>,
    /// Controlled open state of the format menu.
    pub format_open: Prop<Option<bool>>,
    /// Opens the format menu on mount, without taking focus.
    #[prop(default)]
    pub default_format_open: Prop<bool>,
    /// Pins one step of the size ladder, for the trigger and the panel.
    pub size: Prop<Option<Size>>,
    /// Text beside the color tile.
    #[prop(default)]
    pub trigger_label: Prop<SharedString>,
    /// Side of the label.
    #[prop(default)]
    pub trigger_label_position: Prop<TriggerLabelPosition>,
    /// Shows the hex text in the trigger.
    #[prop(default = true)]
    pub trigger_show_value: Prop<bool>,
    /// Adds a remove button inside the trigger.
    #[prop(default)]
    pub trigger_show_remove: Prop<bool>,
    /// Controlled open state of the panel.
    pub open: Prop<Option<bool>>,
    /// Initial open state when uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
}

/// The events of a [`ColorPickerPopover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorPickerPopoverEvent {
    /// The color changes: the string in the current format, and every other writing of it.
    #[args(value, parsed)]
    ValueChange(SharedString, ParsedColor),
    /// Another format was picked.
    FormatChange(ColorFormat),
    /// The panel should open or close.
    OpenChange(bool),
    /// The remove button was pressed.
    TriggerRemove,
}

/// A trigger that opens the color picker panel in a popover.
#[component]
pub fn ColorPickerPopover(
    props: ColorPickerPopoverProps,
    cx: Scope<ColorPickerPopoverEvent>,
) -> impl IntoElement {
    let _size = scope_size(move || props.size.get());
    let picker = Picker::new(
        props.value,
        props.default_value,
        props.format,
        props.default_format,
        Rc::new(move |value, parsed| {
            cx.emit(ColorPickerPopoverEvent::ValueChange(value, parsed))
        }),
        Rc::new(move |format| cx.emit(ColorPickerPopoverEvent::FormatChange(format))),
    );
    let options = PanelOptions {
        swatches: props.swatches,
        hide_eyedropper: props.hide_eyedropper,
        format_open: props.format_open,
        default_format_open: props.default_format_open.get_untracked(),
    };
    let own = signal(props.default_open.get_untracked());
    let controlled = props.open;
    let open = computed(move || controlled.get().unwrap_or_else(|| own.get()));
    let set_open = move |next: bool| {
        if next != open.get_untracked() {
            own.set(next);
            cx.emit(ColorPickerPopoverEvent::OpenChange(next));
        }
    };
    let trigger = Trigger {
        picker,
        value: props.value,
        label: props.trigger_label,
        position: props.trigger_label_position,
        show_value: props.trigger_show_value,
        open,
    };
    let show_remove = computed(move || props.trigger_show_remove.get());
    view().flex_col().items_start().child(dynamic(move || {
        let removable = show_remove.get();
        untracked(|| {
            let node = element_ref();
            let square = element_ref();
            let toggle = move || set_open(!open.get_untracked());
            let (field, anchor) = if removable {
                let anchor = element_ref();
                let remove = move || cx.emit(ColorPickerPopoverEvent::TriggerRemove);
                (
                    removable_field(trigger, anchor, node, toggle, remove).into_element(),
                    anchor,
                )
            } else {
                (plain_trigger(trigger, node, toggle).into_element(), node)
            };
            let popup = popover(
                Popover {
                    open,
                    close: Rc::new(move || set_open(false)),
                    anchor,
                    hole: anchor,
                    available: signal(0.0),
                    initial_focus: square,
                    trigger: node,
                },
                panel_radius,
                move || panel(picker, options, square, true),
            );
            vec![field, popup.into_element()]
        })
    }))
}

/// 触发器要显示的东西。
#[derive(Clone, Copy)]
struct Trigger {
    picker: Picker,
    value: Prop<Option<SharedString>>,
    label: Prop<SharedString>,
    position: Prop<TriggerLabelPosition>,
    show_value: Prop<bool>,
    open: Memo<bool>,
}

impl Trigger {
    /// 6 位大写 hex;受控值解析不了时原样显示。
    fn text(self) -> SharedString {
        match self.value.get() {
            Some(value) if parse_color(&value).is_none() => value,
            _ => {
                let mut color = self.picker.state.get().color;
                color.a = 1.0;
                hex_text(color).into()
            }
        }
    }

    /// 标签、色块、色值,放进触发器按钮里。
    fn fill(self, button: View) -> View {
        let label = move |side: TriggerLabelPosition| {
            when(
                move || self.position.get() == side && !self.label.get().is_empty(),
                move || {
                    text(move || self.label.get())
                        .px(px(4.0))
                        .whitespace_nowrap()
                        .text_color(color(|p| p.muted_foreground))
                },
            )
        };
        let tile = dynamic(move || {
            let side = match current_size() {
                Size::Default => 20.0,
                Size::Compact => 16.0,
            };
            let picker = self.picker;
            color_tile()
                .color(move || {
                    let color = picker.state.get().color;
                    SharedString::from(format!("#{}", hex_text(color)))
                })
                .size(side)
        });
        button
            .child(label(TriggerLabelPosition::Left))
            .child(tile)
            .child(when(
                move || self.show_value.get(),
                move || text(move || self.text()).whitespace_nowrap(),
            ))
            .child(label(TriggerLabelPosition::Right))
    }

    /// 两种形态共用的按钮外观与语义。
    fn button(self, node: ElementRef, toggle: impl Fn() + 'static) -> View {
        let open = self.open;
        let button = color_transition(typed(view(), TextRole::Body, Weight::NORMAL))
            .element_ref(&node)
            .flex_row()
            .items_center()
            .gap(move || -> Length { px(item_gap()).into() })
            .font_family(SANS.family)
            .tabular_nums()
            .text_color(color(|p| p.foreground))
            .cursor(Cursor::Pointer)
            .focus_visible(|s| {
                s.outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
            })
            .focusable(true)
            .role(AccessibilityRole::Button)
            .label(move || {
                let mut name = self.label.get().to_string();
                if self.show_value.get() {
                    if !name.is_empty() {
                        name.push(' ');
                    }
                    name.push_str(&self.text());
                }
                if name.is_empty() {
                    name.push_str("Color");
                }
                name
            })
            .accessibility_state(move || AccessibilityState {
                expanded: Some(open.get()),
                has_popup: true,
                ..AccessibilityState::default()
            })
            .on_press(move |_: &PressEvent| toggle());
        self.fill(button)
    }
}

fn trigger_pad() -> f32 {
    match current_size() {
        Size::Default => 8.0,
        Size::Compact => 6.0,
    }
}

fn plain_trigger(
    trigger: Trigger,
    node: ElementRef,
    toggle: impl Fn() + 'static,
) -> impl IntoElement {
    let open = trigger.open;
    let hovered = signal(false);
    trigger
        .button(node, toggle)
        .test_id("zx-color-trigger")
        .h(move || -> Length { px(sizes(None).control).into() })
        .px(move || -> Length { px(trigger_pad()).into() })
        .border(px(1.0))
        .border_color(color(|p| p.border))
        .rounded(radius(|r| r.control))
        .bg(move || {
            let p = palette();
            rgba_of(if open.get() {
                p.active
            } else if hovered.get() {
                p.hover
            } else {
                0
            })
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
}

/// 触发器加移除按钮:边框在外层,两段共用一个横向高亮,缝隙点击不代触发。
fn removable_field(
    trigger: Trigger,
    field: ElementRef,
    node: ElementRef,
    toggle: impl Fn() + 'static,
    remove: impl Fn() + 'static,
) -> impl IntoElement {
    let open = trigger.open;
    let group = group();
    let highlight = highlight(group.clone()).over_selected();
    let segment = || -> Length { px(corner(5.0, 17.0)).into() };
    // `Group::item` 占用元素引用,弹层归还焦点用的引用套在外层
    let opener = group.item(0, || false, || false);
    let remover = group.item(1, || false, || false);
    let x_hovered = signal(false);

    let button = opener.attach(
        view()
            .flex_row()
            .items_stretch()
            .rounded(segment)
            .bg(move || rgba_of(if open.get() { palette().active } else { 0 }))
            .child(
                trigger
                    .button(node, toggle)
                    .test_id("zx-color-trigger")
                    .px(move || -> Length { px(trigger_pad() - 2.0).into() })
                    .rounded(segment),
            ),
    );
    let close = remover.attach(
        color_transition(view())
            .flex_row()
            .items_center()
            .justify_center()
            .w(move || -> Length {
                px(match current_size() {
                    Size::Default => 28.0,
                    Size::Compact => 24.0,
                })
                .into()
            })
            .rounded(segment)
            .cursor(Cursor::Pointer)
            .text_color(move || {
                let p = palette();
                rgba(if x_hovered.get() {
                    p.foreground
                } else {
                    p.muted_foreground
                })
            })
            .focus_visible(|s| {
                s.outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
            })
            .focusable(true)
            .role(AccessibilityRole::Button)
            .label("Remove color")
            .on_mouse_enter(move |_: &MouseEvent| x_hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| x_hovered.set(false))
            .on_press(move |_: &PressEvent| remove())
            .child(
                view()
                    .accessibility_elements_hidden(true)
                    .child(glyph_with(Glyph::Close, Some(14.0), None)),
            ),
    );
    let inner = highlight
        .attach(view(), |_| {})
        .flex_row()
        .items_stretch()
        .relative()
        .child(highlight.follower_view().bg(color(|p| p.hover)).rounded(segment))
        .child(button)
        .child(close);
    view()
        .element_ref(&field)
        .test_id("zx-color-field")
        .flex_row()
        .items_stretch()
        .h(move || -> Length { px(sizes(None).control).into() })
        .p(px(2.0))
        .border(px(1.0))
        .border_color(color(|p| p.border))
        .rounded(radius(|r| r.control))
        .child(inner)
}
