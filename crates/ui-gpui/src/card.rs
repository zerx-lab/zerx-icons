//! `CardGroup`、`Card` 与卡片部件。手感记录见 `components/card/craft.md`。
//!
//! 卡片自己排版类型化的部件([`CardPart`]);整卡点击是一个铺满的 `gpui_kit::base::Button`,
//! 动作按钮画在它上面,并拦下自己的点击。

use std::rc::Rc;

use gpui_kit::base::{Button as BaseButton, LayoutDirection, LogicalStyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, ImageSource, InteractiveElement as _,
    IntoElement, KeyboardButton, Length, MouseButton, ObjectFit, ParentElement, Refineable as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    StyledImage as _, Toggled, Window, div, img, px, relative,
};

use crate::button::ButtonIcon;
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph, stroke_scope};
use crate::primitives::{
    Group, Highlight, Pressed, TextExt as _, TextRole, Tier, Weight, ease, press, timed,
};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, focus_ring, resolve_size, scoped};
use crate::tokens::Timing;

/// Inter 的大写字母高度与字号之比:`text-box: trim-both cap alphabetic` 按它裁。
const CAP_HEIGHT: f32 = 0.727;
/// 按钮悬停时图标线宽增加的量。
const STROKE_HOVER: f32 = 0.5;
/// 分隔线与描边是 `border` 的这个不透明度。
const HAIRLINE: f32 = 0.6;
/// 强调色图标方块的底色占比。
const ACCENT_TINT: f32 = 0.16;
/// `external` 的右上箭头,以及它的水平镜像。
const EXTERNAL: &[&str] = &["M7.05 16.95L16.95 7.05", "M8.46 7.05h8.49v8.49"];
const EXTERNAL_RTL: &[&str] = &["M16.95 16.95L7.05 7.05", "M15.54 7.05H7.05v8.49"];

/// 部件自己的子元素 id。
pub(crate) fn part_id(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(id.clone().into(), name.into())
}

/// 卡片内容的排布方向。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardOrientation {
    /// 纵向堆叠。
    #[default]
    Card,
    /// 横向一行。
    Inline,
}

/// 整组(分离时是每张卡)的边框。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardBorder {
    #[default]
    None,
    Outlined,
}

/// 一组卡片:网格布局,一个二维的悬停高亮,连成一块时画分隔线。
///
/// ```ignore
/// CardGroup::new("features")
///     .orientation(CardOrientation::Inline)
///     .child(Card::new("spring").on_click(|_, _, _| {}).child(
///         CardHeader::new().child(CardTitle::new("Spring motion")),
///     ))
/// ```
#[derive(IntoElement)]
pub struct CardGroup {
    id: ElementId,
    orientation: CardOrientation,
    columns: usize,
    border: CardBorder,
    separated: bool,
    fluid_hover: bool,
    cards: Vec<Card>,
    style: StyleRefinement,
}

impl CardGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            orientation: CardOrientation::default(),
            columns: 1,
            border: CardBorder::default(),
            separated: false,
            fluid_hover: true,
            cards: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn orientation(mut self, orientation: CardOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }

    pub fn border(mut self, border: CardBorder) -> Self {
        self.border = border;
        self
    }

    /// 卡片间隔 8px 分开,而不是用分隔线连成一块。
    pub fn separated(mut self, separated: bool) -> Self {
        self.separated = separated;
        self
    }

    /// 在可点击卡片间滑动的共用悬停高亮,默认开。
    pub fn fluid_hover(mut self, fluid_hover: bool) -> Self {
        self.fluid_hover = fluid_hover;
        self
    }

    pub fn child(mut self, card: Card) -> Self {
        self.cards.push(card);
        self
    }

    pub fn children(mut self, cards: impl IntoIterator<Item = Card>) -> Self {
        self.cards.extend(cards);
        self
    }
}

impl Styled for CardGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 组传给每张卡的设置。
#[derive(Clone, Copy)]
struct InGroup {
    orientation: CardOrientation,
    separated: bool,
    outlined: bool,
    fluid_hover: bool,
    divider_bottom: bool,
    divider_end: bool,
    /// RTL 多列时的网格位置(列, 行),从 1 起:taffy 的网格不会自己镜像。
    place: Option<(i16, i16)>,
}

impl RenderOnce for CardGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            orientation,
            columns,
            border,
            separated,
            fluid_hover,
            cards,
            style,
        } = self;
        let group = Group::new(part_id(&id, "zx-card-group"), window, cx);
        let count = cards.len();
        // 列数或卡片数变了:高亮直接到位,不从旧位置滑过去。
        let layout = window.use_keyed_state(part_id(&id, "zx-card-layout"), cx, |_, _| {
            (count, columns)
        });
        if *layout.read(cx) != (count, columns) {
            layout.update(cx, |layout, _| *layout = (count, columns));
            group.jump(cx);
        }

        let outlined = border == CardBorder::Outlined;
        let rtl = LayoutDirection::global(cx).is_rtl();
        let active = group.active(cx);
        // 多张选中时只让出第一张旁边的线。
        let selected = cards.iter().position(|card| card.selected);
        let lit = |i: usize| selected == Some(i) || active == Some(i);
        let last_row = count.saturating_sub(1) / columns;
        let radius = px(cx.zx().radii().container);
        let border_color = color(cx.zx().colors().border).opacity(HAIRLINE);

        let mut root = group
            .container()
            .grid()
            .grid_cols(columns as u16)
            .w_full()
            .when(separated, |root| root.gap(px(8.)))
            .when(outlined && !separated, |root| {
                root.border_1()
                    .border_color(border_color)
                    .rounded(radius)
                    .overflow_hidden()
            });
        root.style().refine(&style);
        // 触屏没有悬停。
        if fluid_hover && !window.last_input_was_touch() {
            root = root.highlight(Highlight::new().radius(radius));
        }

        root.children(cards.into_iter().enumerate().map(|(i, mut card)| {
            let divided = !separated && !lit(i);
            let column = i % columns;
            card.group = Some(InGroup {
                orientation,
                separated,
                outlined,
                fluid_hover,
                divider_bottom: divided && i / columns < last_row && !lit(i + columns),
                divider_end: divided && column + 1 < columns && i + 1 < count && !lit(i + 1),
                place: (rtl && columns > 1)
                    .then(|| ((columns - column) as i16, (i / columns + 1) as i16)),
            });
            // 只有点了有反应的卡进入高亮。
            let hoverable = card.overlay().is_some();
            group.item(i, card).disabled(!hoverable)
        }))
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 一张卡片。给了 `on_click` 或 `href` 就整卡可点。
#[derive(IntoElement)]
pub struct Card {
    id: ElementId,
    href: Option<SharedString>,
    external: bool,
    on_click: Option<ClickHandler>,
    label: Option<SharedString>,
    selected: bool,
    disabled: bool,
    dismissible: bool,
    dismiss_on_hover: bool,
    on_dismiss: Option<Handler>,
    size: Option<ZxSize>,
    parts: Vec<CardPart>,
    style: StyleRefinement,
    group: Option<InGroup>,
}

#[derive(Clone, Copy, PartialEq)]
enum Overlay {
    Link,
    Button,
}

impl Card {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            href: None,
            external: false,
            on_click: None,
            label: None,
            selected: false,
            disabled: false,
            dismissible: false,
            dismiss_on_hover: true,
            on_dismiss: None,
            size: None,
            parts: Vec::new(),
            style: StyleRefinement::default(),
            group: None,
        }
    }

    /// 让整张卡片成为链接。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// 在新标签页打开 `href`。gpui 的 `open_url` 总是开新页,这里只为与其他目标的 API 一致。
    pub fn external(mut self, external: bool) -> Self {
        self.external = external;
        self
    }

    /// 让整张卡片成为按钮;有 `href` 时挂在链接上。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// 整卡链接或按钮的可访问名称,缺省用标题。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// 仅在悬停或聚焦时显示关闭按钮,默认开。
    pub fn dismiss_on_hover(mut self, dismiss_on_hover: bool) -> Self {
        self.dismiss_on_hover = dismiss_on_hover;
        self
    }

    /// 按下关闭按钮时调用,移除卡片由调用方完成。
    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// 卡片及其部件的尺寸。不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn child(mut self, part: impl Into<CardPart>) -> Self {
        self.parts.push(part.into());
        self
    }

    fn overlay(&self) -> Option<Overlay> {
        if self.disabled {
            None
        } else if self.href.is_some() {
            Some(Overlay::Link)
        } else {
            self.on_click.is_some().then_some(Overlay::Button)
        }
    }

    fn title(&self) -> Option<SharedString> {
        self.parts.iter().find_map(|part| {
            let CardPart::Header(header) = part else {
                return None;
            };
            header.parts.iter().find_map(|part| match part {
                CardHeaderPart::Title(title) => Some(title.0.clone()),
                _ => None,
            })
        })
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 卡片的部件。
pub enum CardPart {
    Media(CardMedia),
    Image(CardImage),
    Header(CardHeader),
    Content(CardContent),
    Footer(CardFooter),
}

/// 头部的部件。
pub enum CardHeaderPart {
    Media(CardMedia),
    Title(CardTitle),
    Description(CardDescription),
    Action(CardAction),
}

macro_rules! part_from {
    ($target:ident: $($source:ident => $variant:ident),+) => {$(
        impl From<$source> for $target {
            fn from(part: $source) -> Self {
                Self::$variant(part)
            }
        }
    )+};
}

part_from!(CardPart: CardMedia => Media, CardImage => Image, CardHeader => Header,
    CardContent => Content, CardFooter => Footer);
part_from!(CardHeaderPart: CardMedia => Media, CardTitle => Title,
    CardDescription => Description, CardAction => Action);

/// 图标、标题、描述和操作。
#[derive(Default)]
pub struct CardHeader {
    parts: Vec<CardHeaderPart>,
}

impl CardHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, part: impl Into<CardHeaderPart>) -> Self {
        self.parts.push(part.into());
        self
    }
}

/// 标题,卡片选中时变半粗。
pub struct CardTitle(SharedString);

impl CardTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}

/// 弱化的说明文字。
pub struct CardDescription(SharedString);

impl CardDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}

macro_rules! container_part {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Default)]
        pub struct $name {
            children: Vec<AnyElement>,
        }

        impl $name {
            pub fn new() -> Self {
                Self::default()
            }
        }

        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(elements);
            }
        }
    };
}

container_part!(
    /// 固定在头部末端上角的控件,可单独点击。
    CardAction
);
container_part!(
    /// 头部下方的正文。
    CardContent
);
container_part!(
    /// 操作区。inline 卡片里位于行尾,其他情况在内容下方。
    CardFooter
);

/// 图标方块或 logo。
#[derive(Default)]
pub struct CardMedia {
    icon: Option<ButtonIcon>,
    logo: Vec<ImageSource>,
    logo_alt: Option<SharedString>,
    size: Option<f32>,
    accent: bool,
}

impl CardMedia {
    pub fn new() -> Self {
        Self::default()
    }

    /// 放在浅色方块里的图标;传了 `logo` 时忽略。
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn logo(mut self, logo: impl Into<ImageSource>) -> Self {
        self.logo = vec![logo.into()];
        self
    }

    /// 连线的一对 logo。
    pub fn logo_pair(
        mut self,
        first: impl Into<ImageSource>,
        second: impl Into<ImageSource>,
    ) -> Self {
        self.logo = vec![first.into(), second.into()];
        self
    }

    pub fn logo_alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.logo_alt = Some(alt.into());
        self
    }

    /// logo 边长,默认 22。
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// 图标方块用强调色,仅在卡片没有悬停底色时生效。
    pub fn accent(mut self, accent: bool) -> Self {
        self.accent = accent;
        self
    }
}

/// 图片:纵向卡片是 16:9 横幅,inline 卡片是 160px 方图。
pub struct CardImage {
    source: ImageSource,
    alt: Option<SharedString>,
}

impl CardImage {
    pub fn new(source: impl Into<ImageSource>) -> Self {
        Self {
            source: source.into(),
            alt: None,
        }
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = Some(alt.into());
        self
    }
}

/// 卡片内的间距与图标边长,没有对应的 token。
struct Metrics {
    pad: f32,
    space: f32,
    row_pad: f32,
    row_header: f32,
    column_pad: f32,
    media_icon: f32,
    close_icon: f32,
}

impl Metrics {
    const fn of(size: ZxSize) -> Self {
        match size {
            ZxSize::Default => Self {
                pad: 16.0,
                space: 12.0,
                row_pad: 16.0,
                row_header: 14.0,
                column_pad: 14.0,
                media_icon: 18.0,
                close_icon: 15.0,
            },
            ZxSize::Compact => Self {
                pad: 12.0,
                space: 10.0,
                row_pad: 12.0,
                row_header: 10.0,
                column_pad: 10.0,
                media_icon: 16.0,
                close_icon: 13.0,
            },
        }
    }
}

/// 部件排版需要的卡片状态。
struct PartContext {
    id: ElementId,
    size: ZxSize,
    metrics: Metrics,
    inline: bool,
    /// inline 带图时,图以外的部件在一列里。
    in_column: bool,
    tile: bool,
    selected: bool,
    hoverable: bool,
    dismissible: bool,
    /// inline 卡片的头部给显示中的 ✕ 让位。
    reserve_close: bool,
    /// 图片上角的圆角:裁剪圆角的卡片里,gpui 只裁矩形,图要自己带。
    image_radius: f32,
}

struct CardState {
    hovered: bool,
    dismiss_hovered: bool,
    /// 整张卡,只用来判断焦点是否在卡内。
    root: FocusHandle,
    overlay: FocusHandle,
    dismiss: FocusHandle,
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(self.size, cx);
        let overlay_kind = self.overlay();
        let title = self.title();
        let Self {
            id,
            href,
            external: _,
            on_click,
            label,
            selected,
            disabled,
            dismissible,
            dismiss_on_hover,
            on_dismiss,
            size: _,
            parts,
            style,
            group,
        } = self;

        let state = window.use_keyed_state(part_id(&id, "zx-card"), cx, |_, cx| CardState {
            hovered: false,
            dismiss_hovered: false,
            root: cx.focus_handle(),
            overlay: cx.focus_handle(),
            dismiss: cx.focus_handle(),
        });
        let (hovered, dismiss_hovered, root_focus, overlay_focus, dismiss_focus) = {
            let state = state.read(cx);
            let touch = window.last_input_was_touch();
            (
                state.hovered && !touch,
                state.dismiss_hovered && !touch,
                state.root.clone(),
                state.overlay.clone(),
                state.dismiss.clone(),
            )
        };

        let metrics = Metrics::of(size);
        let inline = group.is_some_and(|g| g.orientation == CardOrientation::Inline);
        let single = group.is_none();
        let tile = group.is_some_and(|g| g.separated && g.outlined);
        let hoverable = overlay_kind.is_some() && group.is_none_or(|g| g.fluid_hover);
        let dismiss_shown = dismissible
            && (!dismiss_on_hover || hovered || root_focus.contains_focused(window, cx));
        let has_image = parts.iter().any(|part| matches!(part, CardPart::Image(_)));
        let container = cx.zx().radii().container;
        let radius = px(container);
        let palette = cx.zx().colors();
        let foreground = color(palette.foreground);
        let muted = color(palette.muted_foreground);
        let active = color(palette.active);
        let hover = palette.hover;
        let surface = palette.surface(3);
        let line = color(palette.border).opacity(HAIRLINE);

        let selector = id.clone();
        let mut root = div()
            .id(id.clone())
            .debug_selector(move || format!("zx-card-{selector}"))
            .relative()
            .min_w_0()
            .min_h(px(60.))
            .zx_text(TextRole::Body, size)
            .zx_weight(Weight::Normal)
            .text_color(foreground)
            .map(|root| {
                if inline {
                    root.flex_row_dir(cx)
                        .items_center()
                        .gap(px(metrics.space))
                        .px(px(metrics.row_pad))
                        .when(has_image, |root| root.ps(px(0.), cx))
                } else {
                    root.flex().flex_col().pb(px(metrics.pad))
                }
            })
            .when(single || tile, |root| root.rounded(radius).overflow_hidden())
            .when(tile, |root| root.border_1().border_color(line))
            .when_some(group.and_then(|g| g.place), |root, (column, row)| {
                root.col_start(column).row_start(row)
            })
            .when(disabled, |root| root.opacity(0.5))
            .when(dismissible, |root| root.track_focus(&root_focus))
            .when(dismissible || (single && hoverable), |root| {
                let state = state.clone();
                root.on_hover(move |&hovered, _, cx| {
                    state.update(cx, |state, cx| {
                        state.hovered = hovered;
                        cx.notify();
                    })
                })
            });
        // 单独的卡自己给悬停底色;组里的用共用高亮。
        if single && hoverable {
            let target = color_alpha(hover, if hovered { color(hover).a } else { 0.0 });
            let background = ease(part_id(&id, "zx-card-bg"), target, Tier::Fast, window, cx);
            root = root.bg(background);
        }
        // 使用者的样式最后套上。
        root.style().refine(&style);
        let bordered = tile || style.border_widths.top.is_some();

        if selected {
            root = root.child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(radius)
                    .bg(active),
            );
        }
        let bottom_line = group.is_some_and(|g| g.divider_bottom);
        if bottom_line {
            let selector = id.clone();
            root = root.child(
                div()
                    .debug_selector(move || format!("zx-card-divider-bottom-{selector}"))
                    .absolute()
                    .left_0()
                    .bottom_0()
                    .w_full()
                    .h(px(1.))
                    .bg(line),
            );
        }
        if group.is_some_and(|g| g.divider_end) {
            let selector = id.clone();
            root = root.child(
                div()
                    .debug_selector(move || format!("zx-card-divider-end-{selector}"))
                    .absolute()
                    .top_0()
                    .inset_e(px(0.), cx)
                    // 两条半透明线叠在一起会更亮:交叉的像素只归横线。
                    .bottom(px(if bottom_line { 1. } else { 0. }))
                    .w(px(1.))
                    .bg(line),
            );
        }

        if let Some(kind) = overlay_kind {
            let link = kind == Overlay::Link;
            let selector = id.clone();
            root = root.child(
                BaseButton::new(part_id(&id, "overlay"))
                    .track_focus(&overlay_focus)
                    .debug_selector(move || format!("zx-card-overlay-{selector}"))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .rounded(radius)
                    .cursor_pointer()
                    .when_some(label.or(title), |overlay, label| {
                        overlay.accessibility_label(label)
                    })
                    .when(link, |overlay| overlay.role(Role::Link))
                    .when(selected && !link, |overlay| {
                        overlay.aria_toggled(Toggled::True)
                    })
                    .on_click(move |event, window, cx| {
                        // 链接不响应 Space。
                        if link
                            && let ClickEvent::Keyboard(key) = event
                            && key.button == KeyboardButton::Space
                        {
                            return;
                        }
                        if let Some(on_click) = &on_click {
                            on_click(event, window, cx);
                        }
                        if let Some(href) = &href {
                            cx.open_url(href);
                        }
                    }),
            );
        }

        let context = PartContext {
            id: id.clone(),
            size,
            metrics,
            inline,
            in_column: false,
            tile,
            selected,
            hoverable,
            dismissible,
            reserve_close: inline && dismiss_shown,
            image_radius: if single || tile {
                container - if bordered { 1.0 } else { 0.0 }
            } else {
                2.0
            },
        };
        if inline && has_image {
            let (images, rest): (Vec<_>, Vec<_>) = parts
                .into_iter()
                .partition(|part| matches!(part, CardPart::Image(_)));
            let column_context = PartContext {
                in_column: true,
                ..context
            };
            let column_pad = column_context.metrics.column_pad;
            root = root
                .children(images.into_iter().map(|part| {
                    let CardPart::Image(image) = part else {
                        unreachable!("partition 只留下图片");
                    };
                    render_image(image, &column_context, true, cx)
                }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .justify_center()
                        .gap(px(8.))
                        .min_w_0()
                        .py(px(column_pad))
                        .children(
                            rest.into_iter()
                                .map(|part| render_part(part, &column_context, false, cx))
                                .collect::<Vec<_>>(),
                        ),
                );
        } else {
            for (index, part) in parts.into_iter().enumerate() {
                root = root.child(render_part(part, &context, index == 0, cx));
            }
        }

        if dismissible {
            let metrics = Metrics::of(size);
            let background = match (dismiss_hovered, has_image) {
                (true, true) => color(surface),
                (true, false) => color(hover),
                (false, true) => color_alpha(surface, 0.7),
                (false, false) => color_alpha(hover, 0.0),
            };
            let background = ease(
                part_id(&id, "zx-card-dismiss-bg"),
                background,
                Tier::Fast,
                window,
                cx,
            );
            let ink = ease(
                part_id(&id, "zx-card-dismiss-ink"),
                if dismiss_hovered { foreground } else { muted },
                Tier::Fast,
                window,
                cx,
            );
            let opacity = ease(
                part_id(&id, "zx-card-dismiss-opacity"),
                if dismiss_shown { 1.0 } else { 0.0 },
                Tier::Fast,
                window,
                cx,
            );
            let control = px(cx.zx().radii().control);
            let selector = id.clone();
            root = root.child(
                BaseButton::new(part_id(&id, "dismiss"))
                    .track_focus(&dismiss_focus)
                    .debug_selector(move || format!("zx-card-dismiss-{selector}"))
                    .absolute()
                    .top(px(8.))
                    .inset_e(px(8.), cx)
                    .size(px(28.))
                    .justify_center()
                    .rounded(control)
                    .bg(background)
                    .text_color(ink)
                    .opacity(opacity)
                    .accessibility_label("Dismiss")
                    .on_hover({
                        let state = state.clone();
                        move |&hovered, _, cx| {
                            state.update(cx, |state, cx| {
                                state.dismiss_hovered = hovered;
                                cx.notify();
                            })
                        }
                    })
                    // 看不见时不吞掉本该给卡片的点击。
                    .when(dismiss_shown, |button| {
                        button
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_click(move |_, window, cx| {
                                cx.stop_propagation();
                                if let Some(on_dismiss) = &on_dismiss {
                                    on_dismiss(window, cx);
                                }
                            })
                    })
                    .child(
                        glyph(Glyph::Close)
                            .size(px(metrics.close_icon))
                            .stroke_width(STROKE_WIDTH),
                    )
                    .when(
                        dismiss_focus.is_focused(window) && window.last_input_was_keyboard(),
                        |button| {
                            button.child(
                                focus_ring(cx)
                                    .top(px(-1.))
                                    .bottom(px(-1.))
                                    .left(px(-1.))
                                    .right(px(-1.))
                                    .rounded(control),
                            )
                        },
                    ),
            );
        }

        if disabled {
            // 不接收指针,键盘照常能到卡内按钮。
            root = root.child(div().absolute().top_0().left_0().size_full().occlude());
        }
        if overlay_kind.is_some()
            && overlay_focus.is_focused(window)
            && window.last_input_was_keyboard()
        {
            // 卡片会裁剪,环画在内侧。
            root = root.child(
                focus_ring(cx)
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .rounded(radius),
            );
        }

        scoped(root).size(size)
    }
}

/// 把一段文字按大写字母高度裁掉上下行距:返回每边要收的量。
fn trim(role: TextRole, size: ZxSize) -> f32 {
    let metrics = role.metrics(size);
    (metrics.line_height - metrics.size * CAP_HEIGHT) / 2.0
}

fn render_part(part: CardPart, context: &PartContext, first: bool, cx: &App) -> AnyElement {
    let metrics = &context.metrics;
    let stacked = !context.inline;
    match part {
        CardPart::Media(media) => {
            let start = if context.tile { 13.0 } else { 14.0 };
            div()
                .flex()
                .flex_none()
                .when(context.inline && !context.in_column, |slot| {
                    slot.ms(px(start - metrics.row_pad), cx)
                })
                .child(render_media(media, context, cx))
                .into_any_element()
        }
        CardPart::Image(image) => render_image(image, context, first, cx),
        CardPart::Header(header) => render_header(header, context, cx),
        CardPart::Content(content) => div()
            .flex()
            .flex_col()
            .gap(px(metrics.space))
            .when(stacked, |root| {
                root.pt(px(metrics.space)).px(px(metrics.pad))
            })
            .children(content.children)
            .into_any_element(),
        CardPart::Footer(footer) => div()
            .flex_row_dir(cx)
            .items_center()
            .gap(px(4.))
            .map(|root| {
                if stacked {
                    root.flex_wrap().pt(px(metrics.space)).px(px(metrics.pad))
                } else if context.in_column {
                    root.flex_wrap()
                } else {
                    // ✕ 与行尾按钮在同一角,常留出位置。
                    let end = if context.dismissible {
                        px(40.0 - metrics.row_pad).into()
                    } else {
                        Length::Definite(relative(0.))
                    };
                    root.flex_none().ms(Length::Auto, cx).me(end, cx)
                }
            })
            // 每项单独拦下点击,空白处的点击落到覆盖元素上。
            .children(footer.children.into_iter().enumerate().map(|(index, child)| {
                stop_clicks(
                    ElementId::NamedInteger("zx-card-action".into(), index as u64),
                    child,
                )
            }))
            .into_any_element(),
    }
}

/// 子元素的点击不再传给铺在下面的覆盖元素。
fn stop_clicks(id: ElementId, child: AnyElement) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .flex_none()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(child)
}

fn render_header(header: CardHeader, context: &PartContext, cx: &App) -> AnyElement {
    let metrics = &context.metrics;
    let size = context.size;
    let muted = color(cx.zx().colors().muted_foreground);
    let mut column = div().flex().flex_col().gap(px(4.)).min_w_0();
    let mut action = None;
    for part in header.parts {
        match part {
            CardHeaderPart::Media(media) => {
                column = column.child(
                    div()
                        .flex_row_dir(cx)
                        .mb(px(8.))
                        .child(render_media(media, context, cx)),
                );
            }
            CardHeaderPart::Title(CardTitle(text)) => {
                let trim = if context.inline {
                    trim(TextRole::Subtitle, size)
                } else {
                    0.0
                };
                let weight = if context.selected {
                    Weight::Semibold
                } else {
                    Weight::Normal
                };
                // 两层叠放换字重:看不见的半粗副本占住高度与换行,换字重时不重排。
                column = column.child(
                    div()
                        .debug_selector(|| "zx-card-title".into())
                        .relative()
                        .min_w_0()
                        .my(px(-trim))
                        .zx_text(TextRole::Subtitle, size)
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
                                .w_full()
                                .zx_weight(weight)
                                .child(text),
                        ),
                );
            }
            CardHeaderPart::Description(CardDescription(text)) => {
                column = column.child(
                    div()
                        .min_w_0()
                        .zx_text(TextRole::Subtitle, size)
                        .text_color(muted)
                        .child(text),
                );
            }
            CardHeaderPart::Action(part) => action = Some(part),
        }
    }

    let header = match action {
        Some(action) => div()
            .flex_row_dir(cx)
            .items_start()
            .gap(px(metrics.space))
            .child(column.flex_1())
            .child(div().flex_row_dir(cx).flex_none().relative().children(
                action.children.into_iter().enumerate().map(|(index, child)| {
                    stop_clicks(
                        ElementId::NamedInteger("zx-card-header-action".into(), index as u64),
                        child,
                    )
                }),
            )),
        None => column,
    };
    header
        .debug_selector(|| "zx-card-header".into())
        .map(|header| {
            if context.in_column {
                header
            } else if context.inline {
                header.flex_1().min_w_0().py(px(metrics.row_header))
            } else {
                header.pt(px(metrics.pad)).px(px(metrics.pad))
            }
        })
        .when(context.reserve_close, |header| {
            header.pe(px(40.0 - metrics.row_pad), cx)
        })
        .into_any_element()
}

/// 内描边:浅色图不和页面糊在一起,也不改变布局。
fn outline(cx: &App) -> gpui_kit::Div {
    let ink = if cx.zx().is_dark() { 0xffffff1a } else { 0x0000001a };
    div()
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .border_1()
        .border_color(color(ink))
}

fn render_media(media: CardMedia, context: &PartContext, cx: &App) -> AnyElement {
    let palette = cx.zx().colors();
    let radius = px(cx.zx().radii().item);
    if media.logo.is_empty() {
        let accent = media.accent && !context.hoverable;
        let (background, ink) = if accent {
            (
                color_alpha(palette.accent, ACCENT_TINT),
                color(palette.accent),
            )
        } else {
            (color(palette.hover), color(palette.muted_foreground))
        };
        let size = context.metrics.media_icon;
        return div()
            .debug_selector(|| "zx-card-media".into())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(32.))
            .rounded(radius)
            .bg(background)
            .text_color(ink)
            .children(media.icon.map(|icon| match icon {
                ButtonIcon::Glyph(name) => glyph(name)
                    .size(px(size))
                    .stroke_width(STROKE_WIDTH)
                    .into_any_element(),
                ButtonIcon::Element(element) => element,
            }))
            .into_any_element();
    }

    let side = px(media.size.unwrap_or(22.0));
    let border = color(palette.border);
    let mut row = div()
        .id(part_id(&context.id, "media"))
        .debug_selector(|| "zx-card-media".into())
        .flex_row_dir(cx)
        .items_center()
        .gap(px(6.))
        .when_some(media.logo_alt, |row, alt| {
            row.role(Role::Image).aria_label(alt)
        });
    for (index, source) in media.logo.into_iter().enumerate() {
        if index > 0 {
            row = row.child(div().w(px(8.)).h(px(1.)).bg(border));
        }
        row = row.child(
            div()
                .relative()
                .flex_none()
                .size(side)
                .child(
                    img(source)
                        .size_full()
                        .rounded(radius)
                        .object_fit(ObjectFit::Contain),
                )
                .child(outline(cx).rounded(radius)),
        );
    }
    row.into_any_element()
}

fn render_image(image: CardImage, context: &PartContext, first: bool, cx: &App) -> AnyElement {
    let base = px(2.);
    let outer = px(context.image_radius);
    let rtl = LayoutDirection::global(cx).is_rtl();
    // 纵向时图顶着卡片上边;inline 时顶着起始边。
    let (top_left, top_right, bottom_left, bottom_right) = if context.inline {
        let (left, right) = if rtl { (base, outer) } else { (outer, base) };
        (left, right, left, right)
    } else if first {
        (outer, outer, base, base)
    } else {
        (base, base, base, base)
    };
    div()
        .id(part_id(&context.id, "image"))
        .debug_selector(|| "zx-card-image".into())
        .relative()
        .flex_none()
        .overflow_hidden()
        .map(|frame| {
            if context.inline {
                frame.size(px(160.))
            } else {
                frame.w_full().aspect_ratio(16.0 / 9.0)
            }
        })
        .when_some(image.alt, |frame, alt| {
            frame.role(Role::Image).aria_label(alt)
        })
        .child(
            img(image.source)
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .rounded_tl(top_left)
                .rounded_tr(top_right)
                .rounded_bl(bottom_left)
                .rounded_br(bottom_right)
                .object_fit(ObjectFit::Cover),
        )
        .child(
            outline(cx)
                .rounded_tl(top_left)
                .rounded_tr(top_right)
                .rounded_bl(bottom_left)
                .rounded_br(bottom_right),
        )
        .into_any_element()
}

/// 正文里的一条特性:图标、名称和一两行说明。
#[derive(IntoElement)]
pub struct CardFeature {
    icon: Option<ButtonIcon>,
    title: Option<SharedString>,
    description: Option<SharedString>,
}

impl CardFeature {
    pub fn new() -> Self {
        Self {
            icon: None,
            title: None,
            description: None,
        }
    }

    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl Default for CardFeature {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for CardFeature {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = resolve_size(None, cx);
        let (icon, gap) = match size {
            ZxSize::Default => (16.0, 8.0),
            ZxSize::Compact => (14.0, 4.0),
        };
        let muted = color(cx.zx().colors().muted_foreground);
        let trim = trim(TextRole::Body, size);
        div()
            .debug_selector(|| "zx-card-feature".into())
            .flex_row_dir(cx)
            .items_start()
            .gap(px(gap))
            .children(self.icon.map(|source| {
                div()
                    .flex_none()
                    .mt(px(2.))
                    .text_color(muted)
                    .child(match source {
                        ButtonIcon::Glyph(name) => glyph(name)
                            .size(px(icon))
                            .stroke_width(STROKE_WIDTH)
                            .into_any_element(),
                        ButtonIcon::Element(element) => element,
                    })
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(2.))
                    .min_w_0()
                    .children(self.title.map(|title| {
                        div()
                            .my(px(-trim))
                            .zx_text(TextRole::Body, size)
                            .zx_weight(Weight::Semibold)
                            .child(title)
                    }))
                    .children(self.description.map(|description| {
                        div()
                            .zx_text(TextRole::Caption, size)
                            .text_color(muted)
                            .child(description)
                    })),
            )
    }
}

/// 卡内按钮的样式。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardButtonVariant {
    Primary,
    Secondary,
    #[default]
    Ghost,
    Link,
}

/// 图标在文字的哪一侧。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardIconPosition {
    Start,
    End,
}

/// 高 28 的卡内按钮,只有颜色变化,没有按压内缩。
#[derive(IntoElement)]
pub struct CardButton {
    id: ElementId,
    variant: CardButtonVariant,
    text: SharedString,
    icon: Option<ButtonIcon>,
    icon_position: Option<CardIconPosition>,
    href: Option<SharedString>,
    external: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl CardButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: CardButtonVariant::default(),
            text: SharedString::default(),
            icon: None,
            icon_position: None,
            href: None,
            external: false,
            disabled: false,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: CardButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 默认:`external` 时在末端,否则在起始侧。
    pub fn icon_position(mut self, position: CardIconPosition) -> Self {
        self.icon_position = Some(position);
        self
    }

    /// 变成链接:点击或 Enter 打开,Space 不触发。
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// 追加外链箭头。
    pub fn external(mut self, external: bool) -> Self {
        self.external = external;
        self
    }

    /// 链接忽略它:要禁用就不要传 `href`。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for CardButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for CardButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let link = self.href.is_some();
        let inert = self.disabled && !link;
        press(part_id(&self.id, "zx-press"), move |pressed| CardButtonBody {
            button: self,
            pressed,
        })
        .disabled(inert)
        .space(!link)
    }
}

#[derive(IntoElement)]
struct CardButtonBody {
    button: CardButton,
    pressed: Pressed,
}

struct CardButtonState {
    hovered: bool,
    focus: FocusHandle,
}

impl RenderOnce for CardButtonBody {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { button, pressed } = self;
        let CardButton {
            id,
            variant,
            text,
            icon,
            icon_position,
            href,
            external,
            disabled,
            on_click,
            style,
        } = button;
        let link = href.is_some();
        let inert = disabled && !link;
        let state = window.use_keyed_state(part_id(&id, "zx-card-button"), cx, |_, cx| {
            CardButtonState {
                hovered: false,
                focus: cx.focus_handle(),
            }
        });
        let focus = state.read(cx).focus.clone();
        let hovered = state.read(cx).hovered && !inert && !window.last_input_was_touch();
        let down = pressed.pressed && !inert;
        let size = resolve_size(None, cx);
        let icon_size = match size {
            ZxSize::Default => 14.0,
            ZxSize::Compact => 12.0,
        };

        let palette = cx.zx().colors();
        let radius = px(cx.zx().radii().control);
        let foreground = color(palette.foreground);
        let clear = color_alpha(palette.hover, 0.0);
        let (background, ink) = match variant {
            CardButtonVariant::Primary => {
                let alpha = match (down, hovered) {
                    (true, _) => 0.8,
                    (false, true) => 0.9,
                    _ => 1.0,
                };
                (foreground.opacity(alpha), color(palette.background))
            }
            CardButtonVariant::Secondary => {
                let alpha = if hovered && !down { 0.8 } else { 1.0 };
                (color(palette.neutral).opacity(alpha), foreground)
            }
            CardButtonVariant::Ghost => {
                if down {
                    (color(palette.active), foreground)
                } else if hovered {
                    (color(palette.hover), foreground)
                } else {
                    (clear, color(palette.muted_foreground))
                }
            }
            CardButtonVariant::Link => (clear, foreground),
        };
        let background = ease("zx-card-button-bg", background, Tier::Fast, window, cx);
        let ink = ease("zx-card-button-ink", ink, Tier::Fast, window, cx);
        let stroke = timed(
            "zx-card-button-stroke",
            if hovered { 1.0 } else { 0.0 },
            Timing::COLOR,
            window,
            cx,
        );
        let underlined = variant == CardButtonVariant::Link && (hovered || down);
        let side = icon.is_some().then(|| {
            icon_position.unwrap_or(if external {
                CardIconPosition::End
            } else {
                CardIconPosition::Start
            })
        });
        let icon = icon.map(|icon| {
            div().flex_none().child(match icon {
                ButtonIcon::Glyph(name) => {
                    glyph(name).size(px(icon_size)).into_any_element()
                }
                ButtonIcon::Element(element) => element,
            })
        });
        let (start_icon, end_icon) = match side {
            Some(CardIconPosition::Start) => (icon, None),
            _ => (None, icon),
        };
        let content = div()
            .flex_row_dir(cx)
            .items_center()
            .gap(px(6.))
            .children(start_icon)
            .child(div().debug_selector(|| "zx-card-button-label".into()).child(text.clone()))
            .children(end_icon)
            .when(external, |content| {
                let arrow = if LayoutDirection::global(cx).is_rtl() {
                    EXTERNAL_RTL
                } else {
                    EXTERNAL
                };
                content.child(glyph(Glyph::Custom(arrow)).flex_none().size(px(13.)))
            });
        let content = stroke_scope(STROKE_WIDTH + STROKE_HOVER * stroke, content);

        let selector = id.clone();
        let mut root = BaseButton::new(id)
            .track_focus(&focus)
            .disabled(inert)
            .debug_selector(move || format!("zx-card-button-{selector}"))
            .relative()
            .flex_none()
            .justify_center()
            .rounded(radius)
            .map(|root| {
                if variant == CardButtonVariant::Link {
                    root
                } else {
                    root.h(px(28.)).px(px(10.))
                }
            })
            .zx_text(TextRole::Caption, size)
            .zx_weight(Weight::Normal)
            .whitespace_nowrap()
            .bg(background)
            .text_color(ink)
            .when(underlined, |root| root.underline())
            .when(!inert, |root| root.cursor_pointer())
            .when(inert, |root| root.opacity(0.5))
            .when(!text.is_empty(), |root| root.accessibility_label(text))
            .when(link, |root| root.role(Role::Link))
            .on_hover({
                let state = state.clone();
                move |&hovered, _, cx| {
                    state.update(cx, |state, cx| {
                        state.hovered = hovered;
                        cx.notify();
                    })
                }
            });
        root.style().refine(&style);

        if !inert {
            // 卡内按钮铺在覆盖元素上面:自己的点击不再往下传。
            root = root
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    if link
                        && let ClickEvent::Keyboard(key) = event
                        && key.button == KeyboardButton::Space
                    {
                        return;
                    }
                    if let Some(on_click) = &on_click {
                        on_click(event, window, cx);
                    }
                    if let Some(href) = &href {
                        cx.open_url(href);
                    }
                });
        }

        root.child(content).when(
            focus.is_focused(window) && window.last_input_was_keyboard(),
            |root| {
                root.child(
                    focus_ring(cx)
                        .top(px(-1.))
                        .bottom(px(-1.))
                        .left(px(-1.))
                        .right(px(-1.))
                        .rounded(radius),
                )
            },
        )
    }
}
