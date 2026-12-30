//! `Breadcrumb`:单行路径,整条共用一个高亮,放不下时从第二步起折进省略号。
//! 手感记录见 `components/breadcrumb/craft.md`。
//!
//! 每步的宽度由本组件决定(文字按排版量,图标与分隔符是定尺寸的盒子),所以折叠在
//! 布局拿到可用宽度的当帧就算完并画出来,不会先溢出再收。

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{A11yDisabledExt as _, Button as BaseButton, LayoutDirection};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, InspectorElementId, InteractiveElement as _, IntoElement, LayoutId,
    ParentElement, Pixels, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Style, StyleRefinement, Styled, TextRun, Window, div, font,
    px, relative, size as gpui_size,
};

use crate::button::ButtonIcon;
use crate::dropdown::{DropdownContent, DropdownMenu, DropdownTrigger};
use crate::glyphs::{Glyph, glyph};
use crate::menu::MenuItem;
use crate::primitives::{Group, Highlight, SANS, Side, TextExt as _, TextRole, Tier, Weight, ease, timed};
use crate::selection::child_id;
use crate::theme::{ActiveZx as _, ZxSize, color, resolve_size, scoped};
use crate::tokens::{Curve, EASE_EXIT, Spring, Timing};
use crate::tooltip::Tooltip;

/// 步骤菜单悬停打开后,指针离开多久才关。
const CLOSE_DELAY: Duration = Duration::from_millis(150);
/// 步骤菜单的最小宽度。
const MENU_MIN_WIDTH: f32 = 128.0;

type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// 一行文字的排版宽度。
pub(crate) fn line_width(
    text: &SharedString,
    font_size: f32,
    weight: Weight,
    window: &Window,
) -> f32 {
    let mut face = font(SANS);
    face.weight = weight.font_weight();
    let run = TextRun {
        len: text.len(),
        font: face,
        ..TextRun::default()
    };
    f32::from(
        window
            .text_system()
            .shape_line(text.clone(), px(font_size), &[run], None)
            .width,
    )
}

/// 分隔符。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum BreadcrumbSeparator {
    #[default]
    Chevron,
    Text(SharedString),
    None,
}

/// 一步里除分隔符外的内容。
#[derive(Default)]
struct Crumb {
    label: Option<SharedString>,
    icon: Option<ButtonIcon>,
    aria_label: Option<SharedString>,
    focus: Option<FocusHandle>,
}

macro_rules! crumb_builders {
    ($name:ident) => {
        impl $name {
            pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
                self.crumb.icon = Some(icon.into());
                self
            }

            /// 只有图标时必须给。
            pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
                self.crumb.aria_label = Some(label.into());
                self
            }
        }
    };
}

/// 链接步骤。
pub struct BreadcrumbLink {
    crumb: Crumb,
    href: Option<SharedString>,
    on_click: Option<Action>,
}

crumb_builders!(BreadcrumbLink);

impl BreadcrumbLink {
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            crumb: Crumb {
                label: (!label.is_empty()).then_some(label),
                ..Crumb::default()
            },
            href: None,
            on_click: None,
        }
    }

    /// 没有 [`Self::on_click`] 时点击打开它。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// 路由跳转。
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.crumb.focus = Some(focus.clone());
        self
    }
}

/// 步骤菜单的一项。
struct MenuOption {
    label: SharedString,
    checked: Option<bool>,
    on_select: Option<Action>,
}

/// 步骤打开的菜单,按内容定宽。
pub struct BreadcrumbMenu {
    open_on_hover: bool,
    options: Vec<MenuOption>,
}

impl Default for BreadcrumbMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl BreadcrumbMenu {
    pub fn new() -> Self {
        Self {
            open_on_hover: false,
            options: Vec::new(),
        }
    }

    /// 指针停在步骤上也打开。
    pub fn open_on_hover(mut self, open_on_hover: bool) -> Self {
        self.open_on_hover = open_on_hover;
        self
    }

    /// 一个跳转项。
    pub fn item(mut self, label: impl Into<SharedString>) -> Self {
        self.options.push(MenuOption {
            label: label.into(),
            checked: None,
            on_select: None,
        });
        self
    }

    /// 单选步骤的一项。
    pub fn option(
        mut self,
        label: impl Into<SharedString>,
        checked: bool,
        on_select: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.options.push(MenuOption {
            label: label.into(),
            checked: Some(checked),
            on_select: Some(Rc::new(on_select)),
        });
        self
    }
}

/// 开菜单或就地展开的步骤。
pub struct BreadcrumbButton {
    crumb: Crumb,
    ellipsis: bool,
    disabled: bool,
    on_click: Option<Action>,
    menu: Option<BreadcrumbMenu>,
    tooltip: Option<SharedString>,
}

crumb_builders!(BreadcrumbButton);

impl BreadcrumbButton {
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            crumb: Crumb {
                label: (!label.is_empty()).then_some(label),
                ..Crumb::default()
            },
            ellipsis: false,
            disabled: false,
            on_click: None,
            menu: None,
            tooltip: None,
        }
    }

    /// 代表折叠起来的中间步骤。
    pub fn ellipsis() -> Self {
        Self {
            ellipsis: true,
            ..Self::new("")
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub fn menu(mut self, menu: BreadcrumbMenu) -> Self {
        self.menu = Some(menu);
        self
    }

    /// 显示在下方;自己的菜单打开时收起。
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.crumb.focus = Some(focus.clone());
        self
    }
}

/// 当前页,不可点。
pub struct BreadcrumbPage {
    crumb: Crumb,
}

crumb_builders!(BreadcrumbPage);

impl BreadcrumbPage {
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        Self {
            crumb: Crumb {
                label: (!label.is_empty()).then_some(label),
                ..Crumb::default()
            },
        }
    }
}

/// 路径里的一步。
pub enum BreadcrumbCrumb {
    Link(BreadcrumbLink),
    Button(Box<BreadcrumbButton>),
    Page(BreadcrumbPage),
}

impl From<BreadcrumbLink> for BreadcrumbCrumb {
    fn from(link: BreadcrumbLink) -> Self {
        Self::Link(link)
    }
}

impl From<BreadcrumbButton> for BreadcrumbCrumb {
    fn from(button: BreadcrumbButton) -> Self {
        Self::Button(Box::new(button))
    }
}

impl From<BreadcrumbPage> for BreadcrumbCrumb {
    fn from(page: BreadcrumbPage) -> Self {
        Self::Page(page)
    }
}

impl BreadcrumbCrumb {
    fn crumb(&self) -> &Crumb {
        match self {
            Self::Link(link) => &link.crumb,
            Self::Button(button) => &button.crumb,
            Self::Page(page) => &page.crumb,
        }
    }

    fn ellipsis(&self) -> bool {
        matches!(self, Self::Button(button) if button.ellipsis)
    }
}

type Overflow = Box<dyn FnOnce(Range<usize>) -> BreadcrumbCrumb>;

/// 面包屑。
///
/// ```ignore
/// Breadcrumb::new("path")
///     .child(BreadcrumbLink::new("Home").href("/"))
///     .child(BreadcrumbPage::new("Breadcrumb"))
/// ```
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    aria_label: SharedString,
    size: Option<ZxSize>,
    separator: BreadcrumbSeparator,
    overflow: Option<Overflow>,
    style: StyleRefinement,
    crumbs: Vec<BreadcrumbCrumb>,
}

impl Breadcrumb {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            aria_label: "Breadcrumb".into(),
            size: None,
            separator: BreadcrumbSeparator::Chevron,
            overflow: None,
            style: StyleRefinement::default(),
            crumbs: Vec::new(),
        }
    }

    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = label.into();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn separator(mut self, separator: BreadcrumbSeparator) -> Self {
        self.separator = separator;
        self
    }

    /// 启用溢出折叠:放不下时从第二步起藏,`build` 按藏起来的步骤下标构造省略号那一步。
    /// 第一步、最后一个链接与当前页始终保留。
    pub fn overflow<C: Into<BreadcrumbCrumb>>(
        mut self,
        build: impl FnOnce(Range<usize>) -> C + 'static,
    ) -> Self {
        self.overflow = Some(Box::new(move |hidden| build(hidden).into()));
        self
    }

    pub fn child(mut self, crumb: impl Into<BreadcrumbCrumb>) -> Self {
        self.crumbs.push(crumb.into());
        self
    }

    pub fn children<C: Into<BreadcrumbCrumb>>(
        mut self,
        crumbs: impl IntoIterator<Item = C>,
    ) -> Self {
        self.crumbs.extend(crumbs.into_iter().map(Into::into));
        self
    }
}

impl Styled for Breadcrumb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 尺寸档对应的几何。
#[derive(Clone, Copy)]
struct Metrics {
    size: ZxSize,
    height: f32,
    pad: f32,
    tail: f32,
    gap: f32,
    max: f32,
    chevron: f32,
    icon: f32,
    font: f32,
}

impl Metrics {
    fn of(size: ZxSize) -> Self {
        let sizes = size.sizes();
        let (height, pad, tail, gap, max, chevron) = match size {
            ZxSize::Default => (28.0, 8.0, 6.0, 6.0, 192.0, 14.0),
            ZxSize::Compact => (24.0, 6.0, 4.0, 4.0, 160.0, 12.0),
        };
        Self {
            size,
            height,
            pad,
            tail,
            gap,
            max,
            chevron,
            icon: sizes.icon,
            font: sizes.body.size,
        }
    }
}

/// 一步的宽度:除文字外的部分和文字本身。
#[derive(Clone, Copy)]
struct Width {
    frame: f32,
    label: f32,
}

impl Width {
    fn total(self) -> f32 {
        self.frame + self.label
    }
}

fn measure_crumb(
    crumb: &Crumb,
    ellipsis: bool,
    last: bool,
    separator: &BreadcrumbSeparator,
    metrics: Metrics,
    window: &Window,
) -> Width {
    let separator_width = match separator {
        BreadcrumbSeparator::None => None,
        _ if last => None,
        BreadcrumbSeparator::Chevron => Some(metrics.chevron),
        BreadcrumbSeparator::Text(text) => {
            Some(line_width(text, metrics.font, Weight::Normal, window))
        }
    };
    let label = crumb.label.as_ref().map_or(0.0, |label| {
        line_width(label, metrics.font, Weight::Normal, window).ceil()
    });
    let parts = usize::from(crumb.icon.is_some() || ellipsis)
        + usize::from(crumb.label.is_some())
        + usize::from(separator_width.is_some());
    let end = if separator_width.is_some() {
        metrics.tail
    } else {
        metrics.pad
    };
    let icon = if crumb.icon.is_some() || ellipsis {
        metrics.icon
    } else {
        0.0
    };
    Width {
        frame: metrics.pad
            + end
            + icon
            + separator_width.unwrap_or(0.0)
            + metrics.gap * parts.saturating_sub(1) as f32,
        label,
    }
}

#[derive(Default)]
struct State {
    focus: HashMap<SharedString, FocusHandle>,
    /// 菜单开着的步骤。
    open: HashSet<SharedString>,
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            aria_label,
            size,
            separator,
            overflow,
            style,
            crumbs,
        } = self;
        let size = resolve_size(size, cx);
        let metrics = Metrics::of(size);
        let state = window.use_keyed_state(child_id(&id, "zx-breadcrumb"), cx, |_, _| {
            State::default()
        });
        let count = crumbs.len();
        let widths: Vec<Width> = crumbs
            .iter()
            .enumerate()
            .map(|(index, crumb)| {
                let mut width = measure_crumb(
                    crumb.crumb(),
                    crumb.ellipsis(),
                    index + 1 == count,
                    &separator,
                    metrics,
                    window,
                );
                // 链接与按钮最宽 `max`。
                if !matches!(crumb, BreadcrumbCrumb::Page(_)) {
                    width.label = width.label.min((metrics.max - width.frame).max(0.0));
                }
                width
            })
            .collect();
        let natural: f32 = widths.iter().map(|w| w.total()).sum();

        let row_id = id.clone();
        let build = move |available: f32, window: &mut Window, cx: &mut App| {
            let mut hidden = 0;
            let mut ellipsis = None;
            let mut ellipsis_width = None;
            if let Some(overflow) = overflow
                && natural > available + 0.5
                && count > 3
            {
                // 省略号那一步:图标加分隔符。
                let width = measure_crumb(
                    &Crumb::default(),
                    true,
                    false,
                    &separator,
                    metrics,
                    window,
                );
                let mut sum = natural + width.total();
                while hidden < count - 3 && sum > available + 0.5 {
                    sum -= widths[1 + hidden].total();
                    hidden += 1;
                }
                ellipsis = Some(overflow(1..1 + hidden));
                ellipsis_width = Some(width);
            }

            let mut shown: Vec<(usize, BreadcrumbCrumb, Width)> = crumbs
                .into_iter()
                .zip(widths)
                .enumerate()
                .filter(|(index, _)| !(1..1 + hidden).contains(index))
                .map(|(index, (crumb, width))| (index, crumb, width))
                .collect();
            if let (Some(crumb), Some(width)) = (ellipsis, ellipsis_width) {
                shown.insert(1, (usize::MAX, crumb, width));
            }
            // 只有当前页收缩,在原地截断。
            let others: f32 = shown
                .iter()
                .filter(|(_, crumb, _)| !matches!(crumb, BreadcrumbCrumb::Page(_)))
                .map(|(.., w)| w.total())
                .sum();

            let group = Group::new(child_id(&row_id, "zx-group"), window, cx);
            let total = shown.len();
            let items: Vec<AnyElement> = shown
                .into_iter()
                .enumerate()
                .map(|(position, (step, crumb, width))| {
                    let mut label_width = width.label;
                    if matches!(crumb, BreadcrumbCrumb::Page(_)) {
                        label_width = label_width.min((available - others - width.frame).max(0.0));
                    }
                    let full = crumb.crumb().label.as_ref().map_or(0.0, |label| {
                        line_width(label, metrics.font, Weight::Normal, window).ceil()
                    });
                    let item = Item {
                        root: &row_id,
                        group: &group,
                        state: &state,
                        separator: &separator,
                        metrics,
                        index: position,
                        step,
                        last: position + 1 == total,
                        frame: width.frame,
                        label_width,
                        cut: label_width + 0.5 < full,
                    };
                    item.element(crumb, window, cx)
                })
                .collect();

            let rtl = LayoutDirection::global(cx).is_rtl();
            group
                .container()
                .highlight(Highlight::new())
                .relative()
                .flex()
                .when(rtl, |this| this.flex_row_reverse())
                .items_center()
                .w(px(available))
                .children(items)
                .into_any_element()
        };

        let mut nav = div()
            .id(id.clone())
            .debug_selector(|| "zx-breadcrumb".into())
            .role(Role::Navigation)
            .aria_label(aria_label)
            .flex()
            .min_w_0()
            .max_w_full()
            .zx_text(TextRole::Body, size);
        nav.style().refine(&style);
        scoped(nav.child(Fit {
            width: natural,
            height: metrics.height,
            build: Some(Box::new(build)),
        }))
        .size(size)
    }
}

type Build = Box<dyn FnOnce(f32, &mut Window, &mut App) -> AnyElement>;

/// 占自然宽度、可被压窄的盒子;拿到实际宽度后在同一帧里排内容。
struct Fit {
    width: f32,
    height: f32,
    build: Option<Build>,
}

impl Element for Fit {
    type RequestLayoutState = ();
    type PrepaintState = AnyElement;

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
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = px(self.width).into();
        style.size.height = px(self.height).into();
        style.min_size.width = px(0.).into();
        style.max_size.width = relative(1.).into();
        style.flex_shrink = 1.0;
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let build = self.build.take().expect("Fit is prepainted once");
        let mut row = build(f32::from(bounds.size.width), window, cx);
        row.layout_as_root(
            gpui_size(
                AvailableSpace::Definite(bounds.size.width),
                AvailableSpace::Definite(bounds.size.height),
            ),
            window,
            cx,
        );
        row.prepaint_at(bounds.origin, window, cx);
        row
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        row: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        row.paint(window, cx);
    }
}

struct Item<'a> {
    root: &'a ElementId,
    group: &'a Group,
    state: &'a Entity<State>,
    separator: &'a BreadcrumbSeparator,
    metrics: Metrics,
    /// 画出来的第几个,决定高亮的相邻关系。
    index: usize,
    /// 在完整路径里的下标;省略号是 `usize::MAX`。
    step: usize,
    last: bool,
    /// 除文字外的宽度与画出的文字宽度。
    frame: f32,
    label_width: f32,
    cut: bool,
}

impl Item<'_> {
    fn element(self, item: BreadcrumbCrumb, window: &mut Window, cx: &mut App) -> AnyElement {
        let Self {
            root,
            group,
            state,
            separator,
            metrics,
            index,
            step,
            last,
            frame,
            label_width,
            cut,
        } = self;
        let ellipsis = item.ellipsis();
        let page = matches!(item, BreadcrumbCrumb::Page(_));
        let link = matches!(item, BreadcrumbCrumb::Link(_));
        let (crumb, href, on_click, disabled, menu, tooltip) = match item {
            BreadcrumbCrumb::Link(link) => (
                link.crumb,
                link.href,
                link.on_click,
                false,
                None,
                None,
            ),
            BreadcrumbCrumb::Button(button) => (
                button.crumb,
                None,
                button.on_click,
                button.disabled,
                button.menu,
                button.tooltip,
            ),
            BreadcrumbCrumb::Page(current) => (current.crumb, None, None, false, None, None),
        };
        let name = crumb
            .aria_label
            .clone()
            .or_else(|| crumb.label.clone())
            .unwrap_or_else(|| "Show hidden steps".into());
        let selector = if ellipsis {
            SharedString::from("ellipsis")
        } else {
            name.clone()
        };
        let key: SharedString = if step == usize::MAX {
            "ellipsis".into()
        } else {
            format!("{step}-{selector}").into()
        };
        let id = child_id(root, key.clone());
        let focus = crumb.focus.clone().unwrap_or_else(|| {
            state.update(cx, |state, cx| {
                state
                    .focus
                    .entry(key.clone())
                    .or_insert_with(|| cx.focus_handle())
                    .clone()
            })
        });
        let focus = focus.tab_stop(!page && !disabled);
        let keyboard = !page && focus.is_focused(window) && window.last_input_was_keyboard();
        let menu_open = state.read(cx).open.contains(&key);
        let lit = group.active(cx) == Some(index);

        let theme = cx.zx();
        let palette = theme.colors();
        let radius = px(theme.radii().item);
        let (muted, foreground) = (color(palette.muted_foreground), color(palette.foreground));
        let ring = color(palette.focus_ring);
        let ink = if page || lit || keyboard || menu_open {
            foreground
        } else {
            muted
        };
        let ink = ease(child_id(&id, "zx-ink"), ink, Tier::Fast, window, cx);
        let rtl = LayoutDirection::global(cx).is_rtl();

        // C3:开菜单的步骤,高亮、聚焦或菜单打开时 chevron 转向下。
        let down = menu.is_some() && (lit || keyboard || menu_open);
        let target = if down { 1.0 } else { 0.0 };
        let turn = timed(
            child_id(&id, "zx-turn"),
            target,
            Timing {
                duration: Spring::SLOW.exit,
                curve: Curve::Bezier(EASE_EXIT),
            },
            window,
            cx,
        );
        let turn = if cx.reduce_motion() { target } else { turn };

        let has_separator = !last && *separator != BreadcrumbSeparator::None;
        let separator = (!last)
            .then(|| match separator {
                BreadcrumbSeparator::None => None,
                BreadcrumbSeparator::Chevron => Some(
                    div()
                        .flex_none()
                        .size(px(metrics.chevron))
                        .child(
                            glyph(if rtl {
                                Glyph::ChevronLeft
                            } else {
                                Glyph::ChevronRight
                            })
                            .rotate(if rtl { -90.0 * turn } else { 90.0 * turn })
                            .size(px(metrics.chevron)),
                        ),
                ),
                BreadcrumbSeparator::Text(text) => Some(div().flex_none().child(text.clone())),
            })
            .flatten()
            .map(|separator| {
                separator
                    .text_color(muted)
                    .debug_selector(|| "zx-crumb-separator".into())
            });

        let icon = if ellipsis {
            Some(glyph(Glyph::Dots).size(px(metrics.icon)).into_any_element())
        } else {
            crumb.icon.map(|icon| {
                match icon {
                    ButtonIcon::Glyph(name) => {
                        glyph(name).size(px(metrics.icon)).into_any_element()
                    }
                    ButtonIcon::Element(element) => element,
                }
            })
        };
        let icon = icon.map(|icon| {
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(metrics.icon))
                .child(icon)
        });
        let label = crumb.label.clone().map(|label| {
            let selector = label.clone();
            div()
                .debug_selector(move || format!("zx-crumb-label-{selector}"))
                .flex_none()
                .whitespace_nowrap()
                .when(cut, |this| this.w(px(label_width)).truncate())
                .child(label)
        });

        let content: Vec<AnyElement> = icon
            .map(IntoElement::into_any_element)
            .into_iter()
            .chain(label.map(IntoElement::into_any_element))
            .chain(separator.map(IntoElement::into_any_element))
            .collect();
        // chevron 字形自带边距,带分隔符的步骤尾部收窄。
        let end = if has_separator {
            metrics.tail
        } else {
            metrics.pad
        };

        let ring_layer = keyboard.then(|| {
            div()
                .debug_selector(|| "zx-crumb-focus".into())
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .border_1()
                .border_color(ring)
                .rounded(radius)
        });
        macro_rules! dress {
            ($element:expr) => {
                $element
                    .relative()
                    .flex()
                    .flex_none()
                    .when(rtl, |this| this.flex_row_reverse())
                    .items_center()
                    .h(px(metrics.height))
                    .gap(px(metrics.gap))
                    .when(rtl, |this| this.pr(px(metrics.pad)).pl(px(end)))
                    .when(!rtl, |this| this.pl(px(metrics.pad)).pr(px(end)))
                    .rounded(radius)
                    .zx_text(TextRole::Body, metrics.size)
                    .zx_weight(Weight::Normal)
                    .text_color(ink)
                    .children(content)
                    .children(ring_layer)
            };
        }

        let element: AnyElement = if page {
            dress!(
                div()
                    .id(id.clone())
                    .role(Role::Link)
                    .aria_label(name)
                    .aria_selected(true)
            )
            .a11y_disabled(true)
            .into_any_element()
        } else if let Some(menu) = menu {
            let open_on_hover = menu.open_on_hover;
            // 按内容定宽,至少与步骤同宽。
            let width = menu_width(&menu, metrics, window).max(frame + label_width);
            let mut panel = DropdownContent::new()
                .aria_label(name.clone())
                .width(px(width));
            for option in menu.options {
                let mut item = MenuItem::new(option.label);
                if let Some(checked) = option.checked {
                    item = item.checked(checked);
                }
                if let Some(select) = option.on_select {
                    item = item.on_select(move |window, cx| select(window, cx));
                }
                panel = panel.child(item);
            }
            let body = dress!(
                div()
                    .id(id.clone())
                    .aria_label(name)
                    .when(!disabled, |this| this.cursor_pointer())
                    .when(disabled, |this| this.opacity(0.5))
            );
            let state = state.clone();
            let open_key = key.clone();
            DropdownMenu::new(child_id(&id, "zx-menu"))
                .trigger_focus(&focus)
                .disabled(disabled)
                .on_open_change(move |open, _, cx| {
                    state.update(cx, |state, cx| {
                        if open {
                            state.open.insert(open_key.clone());
                        } else {
                            state.open.remove(&open_key);
                        }
                        cx.notify();
                    })
                })
                .child(
                    DropdownTrigger::element(body)
                        .open_on_hover(open_on_hover)
                        .close_delay(CLOSE_DELAY),
                )
                .child(panel)
                .into_any_element()
        } else {
            let mut button = BaseButton::new(id.clone())
                .track_focus(&focus)
                .accessibility_label(name)
                .disabled(disabled);
            if link {
                button = button.role(Role::Link);
            }
            if on_click.is_some() || href.is_some() {
                button = button.on_click(move |_, window, cx| match (&on_click, &href) {
                    (Some(click), _) => click(window, cx),
                    (None, Some(href)) => cx.open_url(href),
                    (None, None) => {}
                });
            }
            dress!(button)
                .when(!disabled, |this| this.cursor_pointer())
                .when(disabled, |this| this.opacity(0.5))
                .into_any_element()
        };

        let element = match (tooltip, cut.then(|| crumb.label.clone()).flatten()) {
            (Some(text), _) | (None, Some(text)) => Tooltip::new(child_id(&id, "zx-tooltip"))
                .content(text)
                .side(Side::Bottom)
                .when(menu_open, |tooltip| tooltip.open(false))
                .child(element)
                .into_any_element(),
            (None, None) => element,
        };
        group
            .item(
                index,
                div()
                    .debug_selector(move || format!("zx-crumb-{selector}"))
                    .flex()
                    .flex_none()
                    .child(element),
            )
            .disabled(disabled)
            .into_any_element()
    }
}

/// 菜单按内容定宽:最长的一项加行内边距与勾的位置。
fn menu_width(menu: &BreadcrumbMenu, metrics: Metrics, window: &Window) -> f32 {
    let sizes = metrics.size.sizes();
    let text = menu
        .options
        .iter()
        .map(|option| line_width(&option.label, metrics.font, Weight::Semibold, window))
        .fold(0.0_f32, f32::max);
    let check = if menu.options.iter().any(|option| option.checked.is_some()) {
        sizes.gap + sizes.icon
    } else {
        0.0
    };
    // 面板内边距 4、行内边距,再留 2px 给取整。
    (text.ceil() + check + 2.0 * (4.0 + sizes.pad_row) + 2.0).max(MENU_MIN_WIDTH)
}
