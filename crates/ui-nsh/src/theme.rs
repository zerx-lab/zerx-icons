//! 主题:配色、强调色、圆角、尺寸、减少动态效果,以及尺寸作用域与表面层级。
//!
//! 根配置是整个 app 共用的 signal;尺寸和表面层级走 context,只影响子树。
//! 这里的读取函数都是响应式的:要跟随主题变化,就在闭包里调用。

use std::cell::Cell;

use nsh_core::element::set_color_scheme;
use nsh_core::platform::Appearance;
use nsh_core::prelude::*;

use crate::tokens::{Palette, Radii, Shadow, Sizes};

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum RadiusStyle {
    Sharp,
    #[default]
    Rounded,
    Pill,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum Size {
    #[default]
    Default,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ThemeConfig {
    pub mode: Mode,
    /// `0xRRGGBBAA`;`None` 用 token 里的默认强调色。
    pub accent: Option<u32>,
    pub radius: RadiusStyle,
    pub size: Size,
    /// `None` 跟随系统。
    pub reduced_motion: Option<bool>,
}

/// 弹层比所在表面高几级。
pub const POPUP_OFFSET: u8 = 2;
/// 对话框比所在表面高几级。
pub const DIALOG_OFFSET: u8 = 4;
/// 弹层阴影固定用这一级。
pub const POPUP_SHADOW: u8 = 3;

pub fn set_theme(config: ThemeConfig) {
    global::<ThemeConfig>().set(config);
}

pub fn config() -> ThemeConfig {
    global::<ThemeConfig>().get()
}

pub fn is_dark() -> bool {
    match config().mode {
        Mode::System => dark(),
        Mode::Light => false,
        Mode::Dark => true,
    }
}

/// 当前配色,已带上自定义强调色及由它算出的颜色。
pub fn palette() -> Palette {
    let mut palette = if is_dark() { Palette::DARK } else { Palette::LIGHT };
    if let Some(accent) = config().accent {
        palette.accent = accent;
        palette.focus_ring = accent;
        palette.badge_accent_dot = accent;
        // tokens.json 的 badge-accent-bg:accent 占 15%,在 sRGB 里混
        palette.badge_accent_bg = mix_srgb(accent, palette.background, 0.15);
    }
    palette
}

/// 同 `compiler/tokens.ts` 的 `mixColors`:按预乘 alpha 插值,`share` 是 `first` 的占比。
fn mix_srgb(first: u32, second: u32, share: f32) -> u32 {
    let (first, second) = (first.to_be_bytes(), second.to_be_bytes());
    let weight_first = f32::from(first[3]) / 255.0 * share;
    let weight_second = f32::from(second[3]) / 255.0 * (1.0 - share);
    let alpha = weight_first + weight_second;
    if alpha == 0.0 {
        return 0;
    }
    let channel = |i: usize| {
        ((f32::from(first[i]) * weight_first + f32::from(second[i]) * weight_second) / alpha)
            .round() as u8
    };
    u32::from_be_bytes([
        channel(0),
        channel(1),
        channel(2),
        (alpha * 255.0).round() as u8,
    ])
}

/// 给样式用的颜色绑定:`.bg(color(|p| p.hover))`。
pub fn color(pick: fn(&Palette) -> u32) -> impl Fn() -> AdaptiveColor + Copy + 'static {
    move || rgba(pick(&palette())).into()
}

pub fn radii() -> &'static Radii {
    match config().radius {
        RadiusStyle::Sharp => &Radii::SHARP,
        RadiusStyle::Rounded => &Radii::ROUNDED,
        RadiusStyle::Pill => &Radii::PILL,
    }
}

/// 给样式用的圆角绑定:`.rounded(radius(|r| r.item))`。
pub fn radius(pick: fn(&Radii) -> f32) -> impl Fn() -> Length + Copy + 'static {
    move || px(pick(radii())).into()
}

#[derive(Clone, Copy)]
struct SizeContext(Prop<Option<Size>>);

/// 当前子树的尺寸档:最近的 [`SizeScope`],否则根配置。
pub fn current_size() -> Size {
    use_context::<SizeContext>()
        .and_then(|scope| scope.0.get())
        .unwrap_or_else(|| config().size)
}

/// 组件自己的 `size` 也作用于它的子节点:`own` 返回 `None` 时沿用外层。
/// 返回当前组件实际使用的尺寸档。
pub fn scope_size(own: impl Fn() -> Option<Size> + 'static) -> impl Fn() -> Size + Copy + 'static {
    let outer = use_context::<SizeContext>();
    let resolved: Prop<Option<Size>> =
        Prop::bind(move || own().or_else(|| outer.and_then(|scope| scope.0.get())));
    provide_context(SizeContext(resolved));
    move || resolved.get().unwrap_or_else(|| config().size)
}

/// 组件自己的 `size` 优先于作用域。
pub fn sizes(own: Option<Size>) -> &'static Sizes {
    match own.unwrap_or_else(current_size) {
        Size::Default => &Sizes::DEFAULT,
        Size::Compact => &Sizes::COMPACT,
    }
}

pub fn reduced_motion() -> bool {
    config().reduced_motion.unwrap_or_else(reduce_motion)
}

#[derive(Clone, Copy)]
struct SurfaceContext(Memo<u8>);

/// 当前所在表面的层级,页面是 1。
pub fn surface_level() -> u8 {
    use_context::<SurfaceContext>().map_or(1, |surface| surface.0.get())
}

/// 在当前层级上抬高 `offset` 级(最高 8),提供给之后放置的子节点并返回新层级。
/// TSX 子节点里的 Rust 组件也能读到:它们挂在父组件放置 children 处的 owner 下。
pub fn raise_surface(offset: impl Fn() -> u8 + 'static) -> Memo<u8> {
    let parent = use_context::<SurfaceContext>();
    let level = computed(move || {
        parent
            .map_or(1, |surface| surface.0.get())
            .saturating_add(offset())
            .min(8)
    });
    provide_surface(level);
    level
}

/// 把 [`raise_surface`] 算好的层级提供给之后放置的子节点。
pub(crate) fn provide_surface(level: Memo<u8>) {
    provide_context(SurfaceContext(level));
}

pub fn box_shadows(layers: &[Shadow]) -> impl Iterator<Item = BoxShadow> + '_ {
    layers.iter().map(|layer| BoxShadow {
        offset_x: px(layer.x),
        offset_y: px(layer.y),
        blur: px(layer.blur),
        spread: px(layer.spread),
        color: rgba(layer.color).into(),
        inset: layer.inset,
    })
}

/// `#RRGGBB` 或 `#RRGGBBAA`。
fn parse_hex(hex: &str) -> Option<u32> {
    let digits = hex.strip_prefix('#')?;
    let value = u32::from_str_radix(digits, 16).ok()?;
    match digits.len() {
        6 => Some(value << 8 | 0xFF),
        8 => Some(value),
        _ => None,
    }
}

/// The props of [`ZxTheme`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ZxThemeProps {
    /// `system` follows the platform.
    #[prop(default)]
    pub mode: Prop<Mode>,
    /// `#RRGGBB`; empty keeps the default accent.
    #[prop(default)]
    pub accent: Prop<SharedString>,
    /// Corner style.
    #[prop(default)]
    pub radius: Prop<RadiusStyle>,
    /// Control size.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Forces reduced motion on or off; unset follows the system.
    #[prop(default)]
    pub reduced_motion: Prop<Option<bool>>,
    /// The app.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Sets the app-wide theme. Use one, at the root.
///
/// `light` and `dark` also set NSH's color scheme, so token classes such as `text-foreground` match.
#[component]
pub fn ZxTheme(props: ZxThemeProps) -> impl IntoElement {
    let target = global::<ThemeConfig>();
    let forced = Cell::new(false);
    effect(move || {
        let appearance = match props.mode.get() {
            Mode::System => Appearance::System,
            Mode::Light => Appearance::Light,
            Mode::Dark => Appearance::Dark,
        };
        let force = appearance != Appearance::System;
        // 一直是 system 时不设,免得盖掉 app 在 nsh.json 里写的 `appearance`。
        if force || forced.get() {
            set_color_scheme(appearance);
        }
        forced.set(force);
    });
    effect(move || {
        target.set(ThemeConfig {
            mode: props.mode.get(),
            accent: parse_hex(&props.accent.get()),
            radius: props.radius.get(),
            size: props.size.get(),
            reduced_motion: props.reduced_motion.get(),
        });
    });
    view().flex_1().child(props.children)
}

/// The props of [`Page`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PageProps {
    /// The content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The page background (surface level 1); text inside inherits its color and font.
#[component]
pub fn Page(props: PageProps) -> impl IntoElement {
    view()
        .flex_1()
        .bg(color(|p| p.background))
        .text_color(color(|p| p.foreground))
        .font_family(crate::typography::SANS.family)
        .child(props.children)
}

/// The props of [`Surface`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SurfaceProps {
    /// Levels above the surface below: 2 for a popup, 4 for a dialog.
    #[prop(default)]
    pub offset: Prop<u32>,
    /// The content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A raised surface; above offset 0 it casts the popup shadow.
#[component]
pub fn Surface(props: SurfaceProps) -> impl IntoElement {
    let offset = move || props.offset.get().min(8) as u8;
    let level = raise_surface(offset);
    view()
        .rounded(radius(|r| r.container))
        .bg(move || -> AdaptiveColor { rgba(palette().surface(level.get())).into() })
        // `shadow` 不能绑定闭包,换主题时重建阴影层
        .child(when(
            move || offset() > 0,
            || {
                dynamic(|| {
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .pointer_events(PointerEvents::None)
                        .rounded(radius(|r| r.container))
                        .shadow(box_shadows(palette().shadow(POPUP_SHADOW)))
                })
            },
        ))
        .child(props.children)
}

/// The props of [`SizeScope`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SizeScopeProps {
    /// The size of everything inside; unset keeps the theme's.
    #[prop(default)]
    pub size: Prop<Option<Size>>,
    /// The content.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Overrides the control size for its subtree.
#[component]
pub fn SizeScope(props: SizeScopeProps) -> impl IntoElement {
    provide_context(SizeContext(props.size));
    view().child(props.children)
}
