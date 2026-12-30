//! 色板条,以及独立的 [`ColorSwatch`] 和只展示的 [`ColorTile`]。

use nsh_core::prelude::*;

use super::{Picker, area, checkerboard, corner, rgba_of};
use crate::color::{ColorSwatchItem, css_color, hsv_to_rgb, swatch_selected, to_hsva};
use crate::primitives::{color_transition, group, highlight};
use crate::theme::{color, palette};
use crate::tooltip::{tooltip, tooltip_group};

/// 色板格与格里的色块。
const CELL: f32 = 36.0;
const CHIP: f32 = 28.0;

fn control_radius() -> f32 {
    corner(8.0, 20.0).max(1.0)
}

/// 任意 CSS 颜色 → `0xRRGGBBAA`;认不出的画成透明。
fn packed(input: &str) -> u32 {
    css_color(input).map_or(0, |input| {
        let color = to_hsva(input, 0.0);
        let rgb = hsv_to_rgb(color.h, color.s, color.v);
        u32::from_be_bytes([rgb.r, rgb.g, rgb.b, color.a].map(|c| (c * 255.0).round() as u8))
    })
}

/// 色块:8px 棋盘格加内描边,颜色盖在描边之上,只有半透明色才透出描边。
fn face(side: f32, css: impl Fn() -> SharedString + 'static) -> impl IntoElement {
    view()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .child(
            canvas(move || {
                let radius = control_radius().min(side / 2.0);
                let painter = Painter::new()
                    .begin_path()
                    .round_rect(area(side, side), px(radius))
                    .clip();
                let ring = Bounds::new(
                    point(px(0.5), px(0.5)),
                    size(px(side - 1.0), px(side - 1.0)),
                );
                checkerboard(painter, side, side)
                    .begin_path()
                    .round_rect(ring, px((radius - 0.5).max(0.0)))
                    .stroke_style(rgba(0x7F7F_7F40))
                    .line_width(px(1.0))
                    .stroke()
                    .begin_path()
                    .round_rect(area(side, side), px(radius))
                    .fill_style(rgba(packed(&css())))
                    .fill()
            })
            .w(px(side))
            .h(px(side)),
        )
}

/// 色板网格:整组一个高亮,选中项压在 `foreground` 框上。
pub(super) fn grid(picker: Picker, items: Vec<ColorSwatchItem>) -> impl IntoElement {
    let group = group();
    let highlight = highlight(group.clone()).over_selected();
    // 按住的格,松开前高亮换色并收缩
    let pressed = signal(None::<usize>);
    let selected: Vec<Memo<bool>> = items
        .iter()
        .map(|item| {
            let color = item.color.clone();
            computed(move || swatch_selected(picker.state.get().color, &color))
        })
        .collect();

    let marks = selected.clone();
    // 按住未选中的格时,高亮面换色并每边收缩 1px
    let sunk = move || {
        pressed
            .get()
            .is_some_and(|at| marks.get(at).is_some_and(|selected| !selected.get()))
    };
    let shade = sunk.clone();
    let face_radius = || -> Length { px(corner(9.0, 9999.0)).into() };
    let follower = highlight.follower_view().child(
        view()
            .absolute()
            .inset(move || -> Length { px(if sunk() { 3.0 } else { 2.0 }).into() })
            .rounded(face_radius)
            .bg(move || {
                let p = palette();
                rgba_of(if shade() { p.active } else { p.hover })
            }),
    );

    let cells = items.into_iter().zip(selected).enumerate().map(|(at, (item, selected))| {
        let hovered = signal(false);
        let css = item.color.clone();
        let name = item
            .label
            .clone()
            .unwrap_or_else(|| SharedString::from(format!("Select color {}", item.color)));
        let held = move || selected.get() && pressed.get() == Some(at);
        let inset = move || if held() { 3.0 } else { 2.0 };
        // 选中框:指针在上面时像实心按钮的悬停,按住时内缩、恢复实色
        let frame = color_transition(view())
            .absolute()
            .left(move || -> Length { px(inset()).into() })
            .top(move || -> Length { px(inset()).into() })
            .right(move || -> Length { px(inset()).into() })
            .bottom(move || -> Length { px(inset()).into() })
            .rounded(move || -> Length {
                px((corner(12.0, 24.0).max(1.0) - inset()).max(0.0)).into()
            })
            .bg(color(|p| p.foreground))
            .opacity(move || match (selected.get(), hovered.get() && !held()) {
                (false, _) => 0.0_f32,
                (true, true) => 0.8,
                (true, false) => 1.0,
            })
            .pointer_events(PointerEvents::None);
        let cell = group
            .item(at, || false, || false)
            .attach(view())
            .relative()
            .w(px(CELL))
            .h(px(CELL))
            .p(px((CELL - CHIP) / 2.0))
            .cursor(Cursor::Pointer)
            .focus_visible(|s| {
                s.outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
                    .outline_offset(px(-1.0))
            })
            .rounded(move || -> Length { px(control_radius()).into() })
            .focusable(true)
            .role(AccessibilityRole::Button)
            .label(name)
            .accessibility_state(move || AccessibilityState {
                selected: selected.get(),
                ..AccessibilityState::default()
            })
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .on_press_down(move |_: &PressEvent| pressed.set(Some(at)))
            .on_press_up(move |_: &PressEvent| pressed.set(None))
            .on_press(move |_: &PressEvent| picker.pick(&item.color))
            .child(frame)
            .child(face(CHIP, move || css.clone()));
        match item.label {
            Some(label) => tooltip()
                .content(label)
                .side_offset(2.0)
                .child(cell)
                .into_element(),
            None => cell.into_element(),
        }
    });
    let cells: Vec<AnyElement> = cells.collect();

    // 外扩 4px 让色块与上面字段左右对齐
    view().m(px(-4.0)).child(
        tooltip_group().delay_duration(300.0).child(
            highlight
                .attach(view(), |_| {})
                .relative()
                .flex_row()
                .flex_wrap()
                .test_id("zx-color-swatches")
                .child(follower)
                .children(cells),
        ),
    )
}

/// The props of [`ColorSwatch`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorSwatchProps {
    /// Any CSS color.
    #[prop(default)]
    pub color: Prop<SharedString>,
    /// Edge length in px.
    #[prop(default = 28.0)]
    pub size: Prop<f32>,
    /// Draws the accent ring.
    #[prop(default)]
    pub selected: Prop<bool>,
}

/// The events of a [`ColorSwatch`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ColorSwatchEvent {
    /// The swatch is pressed.
    Click,
}

/// A pressable color chip.
#[component]
pub fn ColorSwatch(props: ColorSwatchProps, cx: Scope<ColorSwatchEvent>) -> impl IntoElement {
    let hovered = signal(false);
    let side = props.size;
    let radius = move || -> Length { px(control_radius().min(side.get() / 2.0)).into() };
    // 悬停和选中:2px 背景色间隙外加 2px 环。`shadow` 不能绑定闭包,换状态时重建
    let halo = dynamic(move || {
        let p = palette();
        let ring = if props.selected.get() {
            Some(p.accent)
        } else {
            hovered.get().then_some(0x7F7F_7F66)
        };
        ring.map(|ring| {
            let layer = |spread: f32, color: u32| BoxShadow {
                offset_x: px(0.0),
                offset_y: px(0.0),
                blur: px(0.0),
                spread: px(spread),
                color: rgba(color).into(),
                inset: false,
            };
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(radius)
                .shadow([layer(2.0, p.background), layer(4.0, ring)])
        })
    });
    view()
        .flex_shrink_0()
        .relative()
        .w(move || -> Length { px(side.get()).into() })
        .h(move || -> Length { px(side.get()).into() })
        .rounded(radius)
        .cursor(Cursor::Pointer)
        .focus_visible(|s| {
            s.outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
        })
        .focusable(true)
        .role(AccessibilityRole::Button)
        .label(move || format!("Select color {}", props.color.get()))
        .accessibility_state(move || AccessibilityState {
            selected: props.selected.get(),
            ..AccessibilityState::default()
        })
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move |_: &PressEvent| cx.emit(ColorSwatchEvent::Click))
        .child(halo)
        .child(dynamic(move || face(side.get(), move || props.color.get())))
}

/// The props of [`ColorTile`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ColorTileProps {
    /// Any CSS color.
    #[prop(default)]
    pub color: Prop<SharedString>,
    /// Edge length in px.
    #[prop(default = 24.0)]
    pub size: Prop<f32>,
}

/// A decorative color chip.
#[component]
pub fn ColorTile(props: ColorTileProps) -> impl IntoElement {
    let side = props.size;
    view()
        .flex_shrink_0()
        .child(dynamic(move || face(side.get(), move || props.color.get())))
}
