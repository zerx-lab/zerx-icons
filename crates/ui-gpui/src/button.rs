//! `Button`:五种样式、两档尺寸、loading、保持按下、链接与快捷键键帽。
//! 手感记录见 `components/button/craft.md`;焦点、Tab、Space 与语义来自 `gpui_kit::base::Button`。

use std::rc::Rc;

use gpui_kit::base::animation::Lerp as _;
use gpui_kit::base::{Button as BaseButton, LogicalStyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement as _, IntoElement,
    KeyboardButton, KeyboardClickEvent, ParentElement, Refineable as _, RenderOnce, Role,
    SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled, Window, div, px,
};

use crate::glyphs::{Glyph, STROKE_WIDTH, Spinner, glyph, stroke_scope};
use crate::kbd::{
    KbdGroup, KbdKeys, KbdTone, aria_key_shortcuts, is_mac_platform, shortcut_caps,
};
use crate::primitives::{Pressed, TextExt as _, TextRole, Tier, Weight, ease, press, timed};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, focus_ring, resolve_size, scoped};
use crate::tokens::{Palette, Timing};

/// 悬停时图标线宽增加的量。
const STROKE_HOVER: f32 = 0.5;

/// 按钮样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Tertiary,
    Ghost,
    Destructive,
}

/// 按钮尺寸。两个 `Icon` 档是正方形,只放图标。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    Default,
    Compact,
    Icon,
    IconCompact,
}

/// 文字前后的图标:内置图标名,或任意元素。
pub enum ButtonIcon {
    Glyph(Glyph),
    Element(AnyElement),
}

impl From<Glyph> for ButtonIcon {
    fn from(glyph: Glyph) -> Self {
        Self::Glyph(glyph)
    }
}

impl From<AnyElement> for ButtonIcon {
    fn from(element: AnyElement) -> Self {
        Self::Element(element)
    }
}

impl ButtonIcon {
    fn into_element(self) -> AnyElement {
        match self {
            Self::Glyph(name) => glyph(name).into_any_element(),
            Self::Element(element) => element,
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 按钮。
///
/// ```ignore
/// Button::new("save")
///     .text("Save")
///     .shortcut("⌘S")
///     .on_click(|_, _, _| {})
/// ```
///
/// 图标按钮用 `ButtonSize::Icon` 加子元素或 [`Self::leading_icon`],并用 [`Self::label`] 给出名称。
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: Option<ButtonSize>,
    style: StyleRefinement,
    text: Option<SharedString>,
    label: Option<SharedString>,
    children: Vec<AnyElement>,
    leading_icon: Option<ButtonIcon>,
    trailing_icon: Option<ButtonIcon>,
    shortcut: Option<KbdKeys>,
    loading: bool,
    active: bool,
    disabled: bool,
    expanded: Option<bool>,
    href: Option<SharedString>,
    focus: Option<FocusHandle>,
    tab_index: isize,
    /// 游走焦点的组(toolbar)里,只有一个按钮留在 Tab 顺序上。
    tab_stop: bool,
    /// 悬停底由外层的整组高亮提供时为 `Some`,值是这一项现在是否亮着。
    lit: Option<bool>,
    /// 开关按钮的读屏角色与按下状态。
    toggled: Option<(Role, bool)>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::default(),
            size: None,
            style: StyleRefinement::default(),
            text: None,
            label: None,
            children: Vec::new(),
            leading_icon: None,
            trailing_icon: None,
            shortcut: None,
            loading: false,
            active: false,
            disabled: false,
            expanded: None,
            href: None,
            focus: None,
            tab_index: 0,
            tab_stop: true,
            lit: None,
            toggled: None,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 不传时高度跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ButtonSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 按钮文字,同时是默认的可访问名称。图标尺寸不显示它。
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// 可访问名称。仅图标按钮必填。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// 图标尺寸里它就是按钮的图标。
    pub fn leading_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    /// 图标尺寸里它就是按钮的图标。
    pub fn trailing_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.trailing_icon = Some(icon.into());
        self
    }

    /// 文字后的键帽,不绑定按键。字符串同 `KbdGroup`(`"mod+k"` 按平台画成 `⌘` `K` 或 `Ctrl` `K`),
    /// 数组每项一个、原样显示。图标尺寸忽略。
    pub fn shortcut(mut self, shortcut: impl Into<KbdKeys>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// 显示加载圈并禁止点击,宽度不变。
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// 固定成“保持按下”色。
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// 打开菜单、气泡等弹层的按钮传它:写给读屏,打开时保持按下色。对话框的触发按钮不传。
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// 变成链接:点击或 Enter 打开 `href`,Space 不触发。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }

    pub fn tab_index(mut self, tab_index: isize) -> Self {
        self.tab_index = tab_index;
        self
    }

    pub(crate) fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    /// 自己不画悬停底,文字与图标按 `lit` 显示悬停态。按下与保持按下的底照常。
    pub(crate) fn lit(mut self, lit: bool) -> Self {
        self.lit = Some(lit);
        self
    }

    pub(crate) fn toggled(mut self, role: Role, on: bool) -> Self {
        self.toggled = Some((role, on));
        self
    }

    /// 点击、Enter(按下时)或 Space(松开时)调用。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Button {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let inert = self.disabled || self.loading;
        let link = self.href.is_some();
        press(self.id.clone(), move |pressed| ButtonBody {
            button: self,
            pressed,
        })
        .disabled(inert)
        .space(!link)
    }
}

/// 文字色、静止、悬停、按下、保持按下。
struct Colors {
    text: u32,
    rest: gpui_kit::Hsla,
    hover: u32,
    down: u32,
    held: u32,
}

fn variant_colors(variant: ButtonVariant, palette: &Palette) -> Colors {
    // 静止时透明的样式用悬停色的透明版,淡入时色相不变。
    let clear = color_alpha(palette.hover, 0.0);
    match variant {
        ButtonVariant::Primary => Colors {
            text: palette.background,
            rest: color(palette.foreground),
            hover: palette.primary_hover,
            down: palette.primary_active,
            held: palette.primary_active,
        },
        ButtonVariant::Secondary => Colors {
            text: palette.foreground,
            rest: color(palette.tint),
            hover: palette.tint_hover,
            down: palette.tint,
            held: palette.tint,
        },
        ButtonVariant::Tertiary => Colors {
            text: palette.foreground,
            rest: clear,
            hover: palette.hover,
            down: palette.active,
            held: palette.active,
        },
        ButtonVariant::Ghost => Colors {
            text: palette.muted_foreground,
            rest: clear,
            hover: palette.hover,
            down: palette.active,
            held: palette.active,
        },
        ButtonVariant::Destructive => Colors {
            text: palette.destructive_tint_foreground,
            rest: color(palette.destructive_tint),
            hover: palette.destructive_tint_hover,
            down: palette.destructive_tint,
            held: palette.destructive_tint_hover,
        },
    }
}

struct ButtonState {
    hovered: bool,
    focus: FocusHandle,
}

/// 按压状态确定之后的按钮本体。
#[derive(IntoElement)]
struct ButtonBody {
    button: Button,
    pressed: Pressed,
}

impl RenderOnce for ButtonBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { button, pressed } = self;
        let Button {
            id,
            variant,
            size,
            style,
            text,
            label,
            children,
            leading_icon,
            trailing_icon,
            shortcut,
            loading,
            active,
            disabled,
            expanded,
            href,
            focus,
            tab_index,
            tab_stop,
            lit,
            toggled,
            on_click,
        } = button;

        let state = window.use_keyed_state("zx-button", cx, |_, cx| ButtonState {
            hovered: false,
            focus: cx.focus_handle(),
        });
        let focus = focus.unwrap_or_else(|| state.read(cx).focus.clone());
        let inert = disabled || loading;
        // 触屏没有悬停。
        let hovered = lit.unwrap_or_else(|| state.read(cx).hovered && !window.last_input_was_touch())
            && !inert;
        let hover = timed(
            "zx-button-hover",
            if hovered { 1.0 } else { 0.0 },
            Timing::COLOR,
            window,
            cx,
        );

        let zx = match size {
            Some(ButtonSize::Default | ButtonSize::Icon) => ZxSize::Default,
            Some(ButtonSize::Compact | ButtonSize::IconCompact) => ZxSize::Compact,
            None => resolve_size(None, cx),
        };
        let sizes = zx.sizes();
        let icon_only = matches!(size, Some(ButtonSize::Icon | ButtonSize::IconCompact));
        let (pad, pad_icon, gap) = match zx {
            ZxSize::Default => (16.0, 12.0, 6.0),
            ZxSize::Compact => (12.0, 8.0, 4.0),
        };
        let caps = match shortcut {
            _ if icon_only => Vec::new(),
            Some(KbdKeys::Shortcut(shortcut)) => shortcut_caps(&shortcut, is_mac_platform(cx)),
            Some(KbdKeys::Caps(mut caps)) => {
                caps.retain(|cap| !cap.is_empty());
                caps
            }
            None => Vec::new(),
        };
        let (start, end) = if icon_only {
            (0.0, 0.0)
        } else {
            let side = |has_icon| if has_icon { pad_icon } else { pad };
            (
                side(leading_icon.is_some()),
                side(trailing_icon.is_some() || !caps.is_empty()),
            )
        };

        let theme = cx.zx();
        let palette = theme.colors();
        let radius = theme.radii().control;
        let colors = variant_colors(variant, palette);
        let mut text_color = color(colors.text);
        if variant == ButtonVariant::Ghost {
            text_color = text_color.lerp(&color(palette.foreground), hover);
        }
        let border = color(palette.border);
        let held = active || expanded == Some(true);
        let background = if held {
            color(colors.held)
        } else if pressed.pressed {
            color(colors.down)
        } else if hovered && lit.is_none() {
            color(colors.hover)
        } else {
            colors.rest
        };
        let background = ease("zx-button-bg", background, Tier::Fast, window, cx);

        let mut root = BaseButton::new(id)
            .track_focus(&focus)
            .tab_index(tab_index)
            .tab_stop(tab_stop)
            .disabled(inert)
            .relative()
            .flex_shrink_0()
            .h(px(sizes.control))
            .when(icon_only, |root| root.w(px(sizes.control)))
            .ps(px(start), cx)
            .pe(px(end), cx)
            .rounded(px(radius))
            .zx_text(TextRole::Body, zx)
            .zx_weight(Weight::Normal)
            .text_color(text_color)
            .whitespace_nowrap()
            .when(!inert, |root| root.cursor_pointer())
            .when(disabled && !loading, |root| root.opacity(0.5))
            .when_some(label.or_else(|| text.clone()), |root, label| {
                root.accessibility_label(label)
            })
            .when(href.is_some(), |root| root.role(Role::Link))
            .when_some(toggled, |root, (role, on)| {
                root.role(role).aria_toggled(if on {
                    gpui_kit::Toggled::True
                } else {
                    gpui_kit::Toggled::False
                })
            })
            .when_some(expanded, |root, expanded| root.aria_expanded(expanded))
            .when(!caps.is_empty(), |root| {
                root.aria_keyshortcuts(aria_key_shortcuts(&caps))
            })
            .on_hover({
                let state = state.clone();
                move |&hovered, _, cx| {
                    state.update(cx, |state, cx| {
                        state.hovered = hovered;
                        cx.notify();
                    })
                }
            });
        // 使用者的样式最后套上,可以覆盖上面的默认值。
        root.style().refine(&style);

        if !inert && (on_click.is_some() || href.is_some()) {
            let link = href.is_some();
            let activate: ClickHandler = Rc::new(move |event, window, cx| {
                if let Some(on_click) = &on_click {
                    on_click(event, window, cx);
                }
                if let Some(href) = &href {
                    cx.open_url(href);
                }
            });
            root = root
                .on_click({
                    let activate = activate.clone();
                    move |event, window, cx| {
                        // Enter 在按下时触发(见下),链接不响应 Space。
                        if let ClickEvent::Keyboard(key) = event
                            && (link || key.button == KeyboardButton::Enter)
                        {
                            return;
                        }
                        activate(event, window, cx);
                    }
                })
                .on_key_down(move |event, window, cx| {
                    if event.keystroke.key == "enter" && !event.keystroke.modifiers.modified() {
                        let click = ClickEvent::Keyboard(KeyboardClickEvent::default());
                        activate(&click, window, cx);
                    }
                });
        }

        // D1–D3:看到的外沿等于根盒子,按下时四边各内缩 `inset`。
        let outer_radius = px(radius + 1.0) - pressed.inset;
        let surface = pressed
            .surface()
            .debug_selector(|| "zx-button-surface".into())
            .rounded(outer_radius);
        if variant == ButtonVariant::Tertiary {
            // 底色固定内缩 1px;环从最外 1px 向里移。
            root = root
                .child(
                    div()
                        .absolute()
                        .top(px(1.))
                        .bottom(px(1.))
                        .left(px(1.))
                        .right(px(1.))
                        .rounded(px(radius))
                        .bg(background),
                )
                .child(surface.border_1().border_color(border));
        } else {
            root = root.child(surface.bg(background));
        }

        let mut content = div()
            .relative()
            .flex_row_dir(cx)
            .items_center()
            .justify_center()
            .gap(px(gap))
            .when(loading, |content| content.opacity(0.0));
        if icon_only {
            content = content
                .when_some(leading_icon, |content, icon| {
                    content.child(
                        div()
                            .flex_shrink_0()
                            .debug_selector(|| "zx-button-leading-icon".into())
                            .child(icon.into_element()),
                    )
                })
                .children(children)
                .when_some(trailing_icon, |content, icon| {
                    content.child(
                        div()
                            .flex_shrink_0()
                            .debug_selector(|| "zx-button-trailing-icon".into())
                            .child(icon.into_element()),
                    )
                });
        } else {
            content = content
                .when_some(leading_icon, |content, icon| {
                    content.child(
                        div()
                            .flex_shrink_0()
                            .debug_selector(|| "zx-button-leading-icon".into())
                            .child(icon.into_element()),
                    )
                })
                .when_some(text, |content, text| {
                    content.child(
                        div()
                            .flex_shrink_0()
                            .debug_selector(|| "zx-button-label".into())
                            .child(text),
                    )
                })
                .children(children)
                .when_some(trailing_icon, |content, icon| {
                    content.child(
                        div()
                            .flex_shrink_0()
                            .debug_selector(|| "zx-button-trailing-icon".into())
                            .child(icon.into_element()),
                    )
                })
                .when(!caps.is_empty(), |content| {
                    let tone = if variant == ButtonVariant::Primary {
                        KbdTone::Inverted
                    } else {
                        KbdTone::Default
                    };
                    content.child(
                        KbdGroup::new(KbdKeys::Caps(caps))
                            .tone(tone)
                            .aria_hidden(true),
                    )
                });
        }
        let content = stroke_scope(STROKE_WIDTH + STROKE_HOVER * hover, content);

        root.child(scoped(content).size(zx))
            .when(loading, |root| {
                root.child(
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .debug_selector(|| "zx-button-spinner".into())
                        .child(scoped(Spinner).size(zx)),
                )
            })
            .when(
                focus.is_focused(window) && window.last_input_was_keyboard(),
                |root| {
                    // 焦点环贴着按钮外沿。
                    root.child(
                        focus_ring(cx)
                            .top(px(-1.))
                            .bottom(px(-1.))
                            .left(px(-1.))
                            .right(px(-1.))
                            .rounded(px(radius + 1.0))
                            .debug_selector(|| "zx-button-focus".into()),
                    )
                },
            )
    }
}
