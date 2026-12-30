//! 主题(深浅色、强调色、圆角、尺寸、减少动态效果),以及区域级的尺寸与表面层级。

use std::cell::Cell;

use gpui_kit::base::{ReduceMotionPreference, set_reduce_motion_preference};
use gpui_kit::{
    AnyElement, App, Bounds, BoxShadow, Div, Element, ElementId, Global, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, Styled, Window, div, point, px, rgba,
};

use crate::primitives::{MONO, SANS};
use crate::tokens::{Palette, Radii, Shadow, Sizes};

/// 深浅色。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    Light,
    Dark,
}

/// 圆角风格。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Radius {
    Sharp,
    #[default]
    Rounded,
    Pill,
}

impl Radius {
    pub const fn radii(self) -> &'static Radii {
        match self {
            Self::Sharp => &Radii::SHARP,
            Self::Rounded => &Radii::ROUNDED,
            Self::Pill => &Radii::PILL,
        }
    }
}

/// 尺寸档位。名字带前缀是为了不和 gpui 的几何类型 `Size` 撞名。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ZxSize {
    #[default]
    Default,
    Compact,
}

impl ZxSize {
    pub const fn sizes(self) -> &'static Sizes {
        match self {
            Self::Default => &Sizes::DEFAULT,
            Self::Compact => &Sizes::COMPACT,
        }
    }
}

/// 默认强调色。
pub const DEFAULT_ACCENT: u32 = Palette::LIGHT.accent;

/// 使用者能改的主题设置。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeConfig {
    pub mode: ThemeMode,
    /// `0xRRGGBBAA`,同时用作焦点环颜色。
    pub accent: u32,
    pub radius: Radius,
    pub size: ZxSize,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            mode: ThemeMode::Light,
            accent: DEFAULT_ACCENT,
            radius: Radius::Rounded,
            size: ZxSize::Default,
        }
    }
}

/// 全局主题。用 [`ActiveZx::zx`] 读,用 [`ZxTheme::set`] / [`ZxTheme::update`] 改。
pub struct ZxTheme {
    config: ThemeConfig,
    colors: Palette,
}

impl Global for ZxTheme {}

impl ZxTheme {
    fn new(config: ThemeConfig) -> Self {
        let mut colors = match config.mode {
            ThemeMode::Light => Palette::LIGHT,
            ThemeMode::Dark => Palette::DARK,
        };
        colors.accent = config.accent;
        colors.focus_ring = config.accent;
        Self { config, colors }
    }

    /// 需要先调用过 [`crate::init`]。
    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn config(&self) -> ThemeConfig {
        self.config
    }

    pub fn mode(&self) -> ThemeMode {
        self.config.mode
    }

    pub fn is_dark(&self) -> bool {
        self.config.mode == ThemeMode::Dark
    }

    pub fn accent(&self) -> u32 {
        self.config.accent
    }

    pub fn radius(&self) -> Radius {
        self.config.radius
    }

    pub fn size(&self) -> ZxSize {
        self.config.size
    }

    /// 当前深浅色的调色板,`accent` 与 `focus_ring` 已换成主题的强调色。
    pub fn colors(&self) -> &Palette {
        &self.colors
    }

    pub fn radii(&self) -> &'static Radii {
        self.config.radius.radii()
    }

    /// 换掉整个主题并重绘所有窗口。
    pub fn set(config: ThemeConfig, cx: &mut App) {
        cx.set_global(Self::new(config));
        sync_base_theme(cx);
        cx.refresh_windows();
    }

    pub fn update(cx: &mut App, f: impl FnOnce(&mut ThemeConfig)) {
        let mut config = Self::global(cx).config;
        f(&mut config);
        Self::set(config, cx);
    }

    /// `None` 表示跟随系统(wasm 与测试环境读不到系统设置,保持当前值)。
    /// 读取用 `cx.reduce_motion()`。
    pub fn set_reduced_motion(reduced: Option<bool>, cx: &mut App) {
        let preference = match reduced {
            Some(true) => ReduceMotionPreference::Reduce,
            Some(false) => ReduceMotionPreference::Allow,
            None => ReduceMotionPreference::System,
        };
        set_reduce_motion_preference(preference, cx);
    }
}

/// `cx.zx()`:读取当前主题。`Context<T>` 解引用到 `App`,同样可用。
pub trait ActiveZx {
    fn zx(&self) -> &ZxTheme;
}

impl ActiveZx for App {
    fn zx(&self) -> &ZxTheme {
        ZxTheme::global(self)
    }
}

pub(crate) fn init(cx: &mut App) {
    if !cx.has_global::<ZxTheme>() {
        cx.set_global(ZxTheme::new(ThemeConfig::default()));
    }
    sync_base_theme(cx);
}

/// gpui-base 的滚动条、文字选区、Markdown 等读它自己的主题,这里跟着本库的主题走。
fn sync_base_theme(cx: &mut App) {
    let theme = ZxTheme::global(cx);
    let dark = theme.is_dark();
    let c = theme.colors;
    let base = gpui_kit::base::Theme::global_mut(cx);
    base.appearance = if dark {
        gpui_kit::base::ThemeAppearance::Dark
    } else {
        gpui_kit::base::ThemeAppearance::Light
    };
    let colors = &mut base.tokens.colors;
    colors.background = color(c.background);
    colors.foreground = color(c.foreground);
    colors.surface = color(c.surface_3);
    colors.surface_foreground = color(c.foreground);
    colors.primary = color(c.foreground);
    colors.primary_foreground = color(c.background);
    colors.secondary = color(c.muted);
    colors.secondary_foreground = color(c.foreground);
    colors.muted = color(c.muted);
    colors.muted_foreground = color(c.muted_foreground);
    colors.accent = color(c.muted);
    colors.accent_foreground = color(c.foreground);
    colors.destructive = color(c.destructive);
    colors.destructive_foreground = color(c.background);
    colors.border = color(c.border);
    colors.input = color(c.input);
    colors.ring = color(c.focus_ring);
    colors.selection = color_alpha(c.accent, 0.3);
    base.tokens.typography.sans = SANS.into();
    base.tokens.typography.mono = MONO.into();
}

/// token 颜色(`0xRRGGBBAA`)转成 gpui 颜色。
pub fn color(value: u32) -> Hsla {
    rgba(value).into()
}

/// 只取 `value` 的 RGB,alpha 由调用处给出,不与原值相乘。`border`、`hover`、`active` 本身半透明,
/// 要按比例变淡(CSS 的 `color-mix(… 60%, transparent)`)用 `color(value).opacity(0.6)`。
pub fn color_alpha(value: u32, alpha: f32) -> Hsla {
    let mut c = color(value);
    c.a = alpha;
    c
}

/// token 阴影转成 gpui 阴影。token 按 CSS 顺序(第一层在最上面),gpui 后画的在上,所以倒序。
pub fn box_shadows(shadows: &[Shadow]) -> Vec<BoxShadow> {
    shadows
        .iter()
        .rev()
        .map(|s| BoxShadow {
            color: color(s.color),
            offset: point(px(s.x), px(s.y)),
            blur_radius: px(s.blur),
            spread_radius: px(s.spread),
            inset: s.inset,
        })
        .collect()
}

/// 键盘焦点环:套在元素外 2px 的 1px 描边。放进 `relative()` 的控件里,只在需要显示时添加。
/// 控件自己的圆角不是 `radii.control` 时,用 `.rounded(..)` 改。
pub fn focus_ring(cx: &App) -> Div {
    let theme = cx.zx();
    div()
        .absolute()
        .top(px(-2.))
        .bottom(px(-2.))
        .left(px(-2.))
        .right(px(-2.))
        .border_1()
        .border_color(color(theme.colors.focus_ring))
        .rounded(px(theme.radii().focus))
}

/// 页面所在的表面层级。
pub const PAGE_SURFACE: u8 = 1;
/// 最高表面层级。
pub const MAX_SURFACE: u8 = 8;
/// 弹层的阴影固定用这一级。
pub const POPUP_SHADOW: u8 = 3;

/// 弹层(菜单、下拉、气泡)的层级:比所在表面高 2 级。
pub const fn popup_level(substrate: u8) -> u8 {
    let level = substrate.saturating_add(2);
    if level > MAX_SURFACE { MAX_SURFACE } else { level }
}

/// 对话框的层级:比所在表面高 4 级。
pub const fn dialog_level(substrate: u8) -> u8 {
    let level = substrate.saturating_add(4);
    if level > MAX_SURFACE { MAX_SURFACE } else { level }
}

/// 给任意可设样式的元素套上某一层的背景与阴影。
pub trait SurfaceExt: Styled + Sized {
    fn zx_surface(self, level: u8, shadow: u8, cx: &App) -> Self {
        let colors = cx.zx().colors();
        self.bg(color(colors.surface(level)))
            .shadow(box_shadows(colors.shadow(shadow)))
    }
}

impl<T: Styled> SurfaceExt for T {}

/// 弹层表面:背景比当前表面高 2 级,阴影 3 级,子树里的嵌套弹层继续往上叠。
pub fn popup_surface(base: impl Styled + IntoElement, cx: &App) -> Scoped {
    let level = popup_level(surface_level());
    scoped(base.zx_surface(level, POPUP_SHADOW, cx)).surface(level)
}

/// 对话框表面:背景与阴影都比当前表面高 4 级。
pub fn dialog_surface(base: impl Styled + IntoElement, cx: &App) -> Scoped {
    let level = dialog_level(surface_level());
    scoped(base.zx_surface(level, level, cx)).surface(level)
}

/// 区域级设置,随元素树向下传。只在渲染(`render` / `request_layout`)期间有效,
/// 事件处理里要用的值在渲染时先取出来。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub size: Option<ZxSize>,
    pub surface: u8,
}

thread_local! {
    static SCOPE: Cell<Scope> = const { Cell::new(Scope { size: None, surface: PAGE_SURFACE }) };
}

fn with_scope<R>(scope: Scope, f: impl FnOnce() -> R) -> R {
    let previous = SCOPE.replace(scope);
    let result = f();
    SCOPE.set(previous);
    result
}

/// 当前区域设置。弹层内容在别处构建时,先存下它,再用 [`Scoped::scope`] 带过去。
pub fn scope() -> Scope {
    SCOPE.get()
}

/// 当前所在表面的层级。
pub fn surface_level() -> u8 {
    scope().surface
}

/// 组件实际使用的尺寸:自己的 `size` 优先,其次所在区域,最后是主题。
pub fn resolve_size(own: Option<ZxSize>, cx: &App) -> ZxSize {
    own.or(scope().size).unwrap_or_else(|| cx.zx().size())
}

/// 让子树使用指定的尺寸或表面层级。自身不产生布局节点。
pub fn scoped(child: impl IntoElement) -> Scoped {
    Scoped {
        child: child.into_any_element(),
        size: None,
        surface: None,
    }
}

pub struct Scoped {
    child: AnyElement,
    size: Option<ZxSize>,
    surface: Option<u8>,
}

impl Scoped {
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn surface(mut self, level: u8) -> Self {
        self.surface = Some(level);
        self
    }

    pub fn scope(mut self, scope: Scope) -> Self {
        self.size = scope.size;
        self.surface = Some(scope.surface);
        self
    }
}

impl Element for Scoped {
    type RequestLayoutState = Scope;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Scope) {
        let outer = scope();
        let inner = Scope {
            size: self.size.or(outer.size),
            surface: self.surface.unwrap_or(outer.surface),
        };
        let layout = with_scope(inner, || self.child.request_layout(window, cx));
        (layout, inner)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        inner: &mut Scope,
        window: &mut Window,
        cx: &mut App,
    ) {
        with_scope(*inner, || self.child.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        inner: &mut Scope,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        with_scope(*inner, || self.child.paint(window, cx));
    }
}
