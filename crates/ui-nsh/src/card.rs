//! 组合式卡片。手感记录见 `components/card/craft.md`。
//!
//! 整卡点击:指针靠卡片根元素的 `on_press`(卡内按钮是更内层的可按元素,不会冒到它),
//! 键盘和读屏靠铺满整卡、不接指针的覆盖元素。整组一个二维 [`highlight`]。

use std::rc::Rc;

use nsh_base::{button as base_button, link as base_link};
use nsh_core::element::{
    ImageSrc, JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes, layout_rtl, open_url,
};
use nsh_core::geometry::deg;
use nsh_core::prelude::*;

use crate::carousel_dots::JsFn;
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph, glyph_with, icon_size_scope, stroke_scope};
use crate::primitives::{Group, Highlight, Press, Tier, color_transition, fade, group, highlight, press};
use crate::theme::{Size, color, is_dark, palette, radius, scope_size};
use crate::tokens::{FontWeight as Weight, Palette};
use crate::typography::{TextRole, type_role, typed};

const MIN_HEIGHT: f32 = 60.0;
/// Inter 的大写字母高与字号之比(1490/2048)。它的升部减大写字母高等于降部,所以上下裁掉的一样多。
const CAP_HEIGHT: f32 = 1490.0 / 2048.0;
const DISMISS: f32 = 28.0;
/// ✕ 显示时横向卡片末端要让出的总宽度。
const DISMISS_RESERVE: f32 = 40.0;
/// inline 图片卡的图片边长。
const IMAGE_SIDE: f32 = 160.0;
/// 覆盖元素和带控件的部件共用的层:原生视图按 `zIndex` 排序,Tab 跟着走,
/// 同层时覆盖元素写在前面,键盘先到整卡;图片在下面,挡不住焦点环。
const PART_Z: i32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum CardOrientation {
    #[default]
    Card,
    Inline,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum CardBorder {
    #[default]
    None,
    Outlined,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum CardButtonVariant {
    Primary,
    Secondary,
    #[default]
    Ghost,
    Link,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum CardIconPosition {
    #[default]
    Start,
    End,
}

/// `logo`:一张图,或两张连成一对(TSX:`src | [src, src]`)。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CardLogo(pub Vec<ImageSrc>);

impl JsValue for CardLogo {
    fn ts_type(types: &mut TsTypes) -> String {
        let one = ImageSrc::ts_type(types);
        format!("({one}) | [{one}, {one}]")
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        // 字符串也有 length,先认出来
        if value.as_string().is_none() && value.field("length")?.get().as_number().is_some() {
            return Ok(Self(vec![
                ImageSrc::from_js(value.index(0)?.get())?,
                ImageSrc::from_js(value.index(1)?.get())?,
            ]));
        }
        Ok(Self(vec![ImageSrc::from_js(value)?]))
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self.0.first() {
            Some(first) => first.to_js(host),
            None => None::<ImageSrc>.to_js(host),
        }
    }
}

struct Metrics {
    pad: f32,
    space: f32,
    row_pad: f32,
    row_header: f32,
    column_pad: f32,
    column_gap: f32,
    media_icon: f32,
    close_icon: f32,
    feature_icon: f32,
    feature_gap: f32,
    button_icon: f32,
}

fn metrics(size: Size) -> &'static Metrics {
    match size {
        Size::Default => &Metrics {
            pad: 16.0,
            space: 12.0,
            row_pad: 16.0,
            row_header: 14.0,
            column_pad: 14.0,
            column_gap: 8.0,
            media_icon: 18.0,
            close_icon: 15.0,
            feature_icon: 16.0,
            feature_gap: 8.0,
            button_icon: 14.0,
        },
        Size::Compact => &Metrics {
            pad: 12.0,
            space: 10.0,
            row_pad: 12.0,
            row_header: 10.0,
            column_pad: 10.0,
            column_gap: 8.0,
            media_icon: 16.0,
            close_icon: 13.0,
            feature_icon: 14.0,
            feature_gap: 4.0,
            button_icon: 12.0,
        },
    }
}

/// Web 的 `text-box: trim-both cap alphabetic`:NSH 没有,用负外边距收掉大写字母上下的行高。
fn cap_trim(role: TextRole) -> Length {
    let role = type_role(role);
    length((role.size * CAP_HEIGHT - role.line_height) / 2.0)
}

fn length(value: f32) -> Length {
    px(value).into()
}

fn alpha(color: u32, factor: f32) -> u32 {
    (color & !0xFF) | ((color & 0xFF) as f32 * factor).round() as u32
}

/// 带透明度的 token 颜色。
fn faded(pick: fn(&Palette) -> u32, factor: f32) -> impl Fn() -> AdaptiveColor + Copy + 'static {
    move || rgba(alpha(pick(&palette()), factor)).into()
}

/// 分隔线和描边:`border` 的 60%。
fn hairline() -> impl Fn() -> AdaptiveColor + Copy + 'static {
    faded(|p| p.border, 0.6)
}

#[derive(Clone)]
struct GroupContext {
    orientation: Prop<CardOrientation>,
    separated: Prop<bool>,
    border: Prop<CardBorder>,
    fluid: Prop<bool>,
    group: Group,
    hover: Highlight,
    /// 下一张卡的登记号;只要求唯一,位置靠量出来的矩形。
    next: Stored<usize>,
}

/// 卡片部件共用的状态。
#[derive(Clone, Copy)]
struct CardContext {
    size: Memo<Size>,
    inline: Memo<bool>,
    /// inline 且带图:图一列,其余部件一列。
    column: Memo<bool>,
    /// 挂着的 `CardImage` 个数。
    images: Signal<u32>,
    hoverable: Memo<bool>,
    title: Signal<SharedString>,
    selected: Prop<bool>,
    /// inline 可关闭卡的 ✕ 正显示着,Header 要让位。
    reserve: Memo<bool>,
    dismissible: Prop<bool>,
}

fn use_card(part: &str) -> CardContext {
    use_context::<CardContext>().unwrap_or_else(|| panic!("{part} 要放在 <Card> 里"))
}

/// The props of [`CardGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardGroupProps {
    /// Stacked content or a horizontal row in each card.
    #[prop(default)]
    pub orientation: Prop<CardOrientation>,
    /// Grid columns.
    #[prop(default = 1)]
    pub columns: Prop<u32>,
    /// `outlined` frames the group, or each card when separated.
    #[prop(default)]
    pub border: Prop<CardBorder>,
    /// Separate tiles with an 8px gap instead of one divided block.
    #[prop(default)]
    pub separated: Prop<bool>,
    /// Shared hover highlight that glides between clickable cards.
    #[prop(default = true)]
    pub fluid_hover: Prop<bool>,
    /// `Card` elements.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A grid of cards sharing one hover highlight.
#[component]
pub fn CardGroup(props: CardGroupProps) -> impl IntoElement {
    let group = group();
    let hover = highlight(group.clone()).over_selected();
    provide_context(GroupContext {
        orientation: props.orientation,
        separated: props.separated,
        border: props.border,
        fluid: props.fluid_hover,
        group,
        hover: hover.clone(),
        next: stored(0),
    });
    let framed = move || props.border.get() == CardBorder::Outlined && !props.separated.get();
    let fluid = props.fluid_hover;
    let follower = hover.clone();
    let grid = view()
        .relative()
        .grid()
        .grid_cols(move || props.columns.get().max(1) as u16)
        .gap(move || length(if props.separated.get() { 8.0 } else { 0.0 }))
        .child(when(
            move || fluid.get(),
            move || {
                follower
                    .follower_view()
                    .bg(color(|p| p.hover))
                    .rounded(radius(|r| r.container))
            },
        ))
        .child(props.children);
    // 边框在外层:高亮和卡片按同一个原点量
    view()
        .w_full()
        .style_when(framed, |s| {
            s.border_1()
                .border_color(hairline())
                .rounded(radius(|r| r.container))
                .overflow_hidden()
        })
        // 容器只接缝隙里的点击,不占 Tab 位
        .child(hover.attach(grid, |_| {}).focusable(false))
}

/// The props of [`Card`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardProps {
    /// Makes the whole card a link.
    pub href: Prop<Option<SharedString>>,
    /// Opens `href` in a new tab.
    #[prop(default)]
    pub external: Prop<bool>,
    /// Accessible name of the card link or button. Falls back to the title.
    pub label: Prop<Option<SharedString>>,
    /// Persistent selected fill and bold title.
    #[prop(default)]
    pub selected: Prop<bool>,
    /// Dims the card and removes its click target.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Shows a dismiss button in the top corner.
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Shows the dismiss button only on hover or focus.
    #[prop(default = true)]
    pub dismiss_on_hover: Prop<bool>,
    /// Called when the dismiss button is pressed. Removing the card is up to you.
    #[prop(default)]
    pub on_dismiss: Prop<JsFn<()>>,
    /// Size of the card and its parts. Omitted, follows the surrounding size setting.
    #[prop(default)]
    pub size: Prop<Option<Size>>,
    /// Card parts.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Card`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardEvent {
    /// The whole card was clicked. Listening makes the card a button.
    Click,
}

/// 覆盖整卡、只给键盘和读屏的可按元素;指针由根元素处理。
fn overlay(
    props_href: Prop<Option<SharedString>>,
    name: Memo<SharedString>,
    selected: Prop<bool>,
    click: Rc<dyn Fn()>,
    emit: Rc<dyn Fn()>,
) -> AnyElement {
    fn ring(s: nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement {
        // 卡片会裁剪,环画在内侧
        s.outline(px(1.0))
            .outline_color(color(|p| p.focus_ring))
            .outline_offset(px(-1.0))
    }
    if props_href.get_untracked().is_some() {
        return base_link()
            .href(move || props_href.get())
            .accessibility_label(move || Some(name.get()))
            // 链接自己打开地址,这里只报告点击
            .on_press(move || emit())
            .absolute()
            .inset(px(0.0))
            .z_index(PART_Z)
            .pointer_events(PointerEvents::None)
            .rounded(radius(|r| r.container))
            .focus_visible(ring)
            .into_element();
    }
    base_button()
        .accessibility_label(move || Some(name.get()))
        .selected(move || selected.get())
        .on_press(move || click())
        .absolute()
        .inset(px(0.0))
        .z_index(PART_Z)
        .pointer_events(PointerEvents::None)
        .rounded(radius(|r| r.container))
        .focus_visible(ring)
        .into_element()
}

/// 这张卡该画的分隔线:`(下, 末端)`。紧邻亮着或(第一张)选中卡片的线不画。
fn dividers(context: &GroupContext, id: usize) -> (bool, bool) {
    if context.separated.get() {
        return (false, false);
    }
    let active = context.hover.active();
    context.group.rects.with(|rects| {
        let Some(own) = rects.get(&id).copied() else {
            return (false, false);
        };
        let selected = rects
            .iter()
            .filter(|&(&other, _)| context.group.selected(other))
            .min_by(|a, b| (a.1.y, a.1.x).partial_cmp(&(b.1.y, b.1.x)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(&other, _)| other);
        let lit = |other: usize| Some(other) == active || Some(other) == selected;
        if lit(id) {
            return (false, false);
        }
        let near = |a: f32, b: f32| (a - b).abs() < 1.0;
        let (bottom, right) = (own.y + own.height, own.x + own.width);
        let below = rects.values().any(|r| r.y > bottom - 1.0);
        let under = rects
            .iter()
            .find(|(_, r)| near(r.y, bottom) && near(r.x, own.x))
            .map(|(&i, _)| i);
        let beside = rects
            .iter()
            .find(|(_, r)| near(r.x, right) && near(r.y, own.y))
            .map(|(&i, _)| i);
        (
            below && !under.is_some_and(lit),
            beside.is_some_and(|i| !lit(i)),
        )
    })
}

/// A card: stacked, or a row inside an inline group. Click it with `onClick` or `href`.
#[component]
pub fn Card(props: CardProps, cx: Scope<CardEvent>) -> impl IntoElement {
    let group = use_context::<GroupContext>();
    let size = scope_size(move || props.size.get());
    let size = computed(size);
    let metric = move || metrics(size.get());

    // 监听在组件体之后才登记,挂载后再看
    let listening = signal(false);
    spawn(async move { listening.set(cx.has_listeners()) });
    let clickable = computed(move || {
        !props.disabled.get() && (listening.get() || props.href.get().is_some())
    });
    let fluid = group.as_ref().map(|g| g.fluid);
    let hoverable = computed(move || clickable.get() && fluid.is_none_or(|fluid| fluid.get()));
    let orientation = group.as_ref().map(|g| g.orientation);
    let inline = computed(move || {
        orientation.is_some_and(|o| o.get() == CardOrientation::Inline)
    });
    let images = signal(0u32);
    let column = computed(move || inline.get() && images.get() > 0);
    let title = signal(SharedString::default());
    let hovered = signal(false);
    let focus_within = signal(false);
    let dismiss_shown = computed(move || {
        !props.dismiss_on_hover.get() || hovered.get() || focus_within.get()
    });
    provide_context(CardContext {
        size,
        inline,
        column,
        images,
        hoverable,
        title,
        selected: props.selected,
        reserve: computed(move || {
            inline.get() && props.dismissible.get() && dismiss_shown.get()
        }),
        dismissible: props.dismissible,
    });

    let emit: Rc<dyn Fn()> = Rc::new(move || cx.emit(CardEvent::Click));
    let click: Rc<dyn Fn()> = {
        let emit = emit.clone();
        Rc::new(move || {
            if clickable.get_untracked() {
                emit();
            }
        })
    };
    let press_root = {
        let click = click.clone();
        move |_: &PressEvent| {
            if !clickable.get_untracked() {
                return;
            }
            if let Some(href) = props.href.get_untracked() {
                drop(open_url(href.to_string()));
            }
            click();
        }
    };

    // 组内:登记位置,画分隔线
    let entry = group.as_ref().map(|context| {
        let id = context.next.with(|next| {
            *next += 1;
            *next
        });
        let selected = props.selected;
        let item = context
            .group
            .item(id, move || !hoverable.get(), move || selected.get());
        (context.clone(), id, item)
    });
    let shape_group = group.as_ref().map(|g| (g.separated, g.border));
    let tile = move || {
        shape_group.is_some_and(|(separated, border)| {
            separated.get() && border.get() == CardBorder::Outlined
        })
    };
    let rounded = move || shape_group.is_none() || tile();
    let single = shape_group.is_none();

    let mut root = view()
        .relative()
        .min_w(px(0.0))
        .min_h(px(MIN_HEIGHT))
        .text_color(color(|p| p.foreground))
        .style_when(
            move || !inline.get(),
            move |s| s.flex_col().pb(move || length(metric().pad)),
        )
        .style_when(
            move || inline.get() && !column.get(),
            move |s| {
                s.flex_row()
                    .items_center()
                    .gap(move || length(metric().space))
                    .px(move || length(metric().row_pad))
            },
        )
        .style_when(column, move |s| {
            s.grid()
                .grid_template_columns(SharedString::from("auto minmax(0, 1fr)"))
                .grid_template_rows(move || {
                    let pad = metric().column_pad;
                    SharedString::from(format!(
                        "minmax({pad}px, 1fr) auto auto auto minmax({pad}px, 1fr)"
                    ))
                })
                .gap_x(move || length(metric().space))
                .pe(move || length(metric().row_pad))
        })
        .style_when(rounded, |s| {
            s.rounded(radius(|r| r.container)).overflow_hidden()
        })
        .style_when(tile, |s| s.border_1().border_color(hairline()))
        // 禁用时不显式写 `Auto`:卡内按钮靠继承一起失效
        .style_when(
            move || props.disabled.get(),
            |s| s.opacity(0.5).pointer_events(PointerEvents::None),
        )
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .style_when(clickable, |s| s.cursor(Cursor::Pointer))
        .on_press(press_root)
        // 键盘焦点归覆盖元素
        .focusable(false);
    // 单独的卡自己给悬停底色
    if single {
        root = color_transition(root).bg(move || -> AdaptiveColor {
            rgba(if hovered.get() && hoverable.get() {
                palette().hover
            } else {
                0
            })
            .into()
        });
    }
    let divider_context = entry.as_ref().map(|(context, id, _)| (context.clone(), *id));
    // 焦点在卡内任意处时显示 ✕
    let node = match &entry {
        Some((_, _, item)) => {
            root = item.attach(root);
            item.node()
        }
        None => {
            let node = element_ref();
            root = root.element_ref(&node);
            node
        }
    };
    node.on_focus_in(move || focus_within.set(true));
    node.on_focus_out(move || focus_within.set(false));

    let name = computed(move || props.label.get().unwrap_or_else(|| title.get()));
    let overlay_click = click;
    let selected = props.selected;

    root.child(when(
        move || selected.get(),
        || {
            view()
                .absolute()
                .inset(px(0.0))
                .rounded(radius(|r| r.container))
                .bg(color(|p| p.active))
                .pointer_events(PointerEvents::None)
        },
    ))
    .child(divider_context.map(|(context, id)| {
        let lines = computed(move || dividers(&context, id));
        view()
            .absolute()
            .inset(px(0.0))
            .pointer_events(PointerEvents::None)
            .child(when(
                move || lines.get().0,
                || {
                    view()
                        .absolute()
                        .left(px(0.0))
                        .right(px(0.0))
                        .bottom(px(0.0))
                        .h(px(1.0))
                        .bg(hairline())
                },
            ))
            .child(when(
                move || lines.get().1,
                move || {
                    view()
                        .absolute()
                        .top(px(0.0))
                        .end(px(0.0))
                        // 交叉的像素只归横线
                        .bottom(move || length(if lines.get().0 { 1.0 } else { 0.0 }))
                        .w(px(1.0))
                        .bg(hairline())
                },
            ))
    }))
    .child(when(clickable, move || {
        overlay(props.href, name, selected, overlay_click.clone(), emit.clone())
    }))
    .child(props.children)
    .child(when(
        move || props.dismissible.get(),
        move || {
            icon_size_scope(move || metric().close_icon);
            dismiss_button(props.on_dismiss, dismiss_shown, images)
        },
    ))
}

fn dismiss_button(
    on_dismiss: Prop<JsFn<()>>,
    shown: Memo<bool>,
    images: Signal<u32>,
) -> impl IntoElement {
    let hovered = signal(false);
    let opacity = animated_value(if shown.get_untracked() { 1.0 } else { 0.0 });
    effect({
        let opacity = opacity.clone();
        move || {
            fade(&opacity, if shown.get() { 1.0 } else { 0.0 }, Tier::Fast);
        }
    });
    let over_image = move || images.get() > 0;
    color_transition(
        base_button()
            .accessibility_label(|| Some(SharedString::from("Dismiss")))
            .on_press(move || on_dismiss.get_untracked().post(()))
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .absolute()
            .top(px(8.0))
            .end(px(8.0))
            .z_index(2)
            .size(px(DISMISS))
            .items_center()
            .justify_center()
            .rounded(radius(|r| r.control))
            .cursor(Cursor::Pointer)
            .focus_visible(|s| {
                s.outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
                    .outline_offset(px(0.0))
            })
            // 看不见时不吞掉本该给卡片的点击;键盘仍能 Tab 到
            .style_when(
                move || !shown.get(),
                |s| s.pointer_events(PointerEvents::None),
            )
            .bind_opacity(&opacity),
    )
    .style_when(over_image, |s| s.backdrop_blur(px(8.0)))
    .bg(move || -> AdaptiveColor {
        let p = palette();
        rgba(match (over_image(), hovered.get()) {
            (true, false) => alpha(p.surface_3, 0.7),
            (true, true) => p.surface_3,
            (false, true) => p.hover,
            (false, false) => 0,
        })
        .into()
    })
    .text_color(move || -> AdaptiveColor {
        let p = palette();
        rgba(if hovered.get() {
            p.foreground
        } else {
            p.muted_foreground
        })
        .into()
    })
    .child(glyph(Glyph::Close))
}

/// The props of the card sections.
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardHeaderProps {
    /// Media, title, description and action.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Header 里的标记:图标留下边距,不按 inline 行首处理。
#[derive(Clone, Copy)]
struct InHeader;

/// Media, title, description and an optional action in the top corner.
#[component]
pub fn CardHeader(props: CardHeaderProps) -> impl IntoElement {
    let card = use_card("CardHeader");
    provide_context(InHeader);
    let metric = move || metrics(card.size.get());
    view()
        .grid()
        .grid_template_columns(SharedString::from("minmax(0, 1fr)"))
        .gap_x(move || length(metric().space))
        .gap_y(px(4.0))
        .min_w(px(0.0))
        .col_start(2)
        .row_start(2)
        .style_when(
            move || !card.inline.get(),
            move |s| {
                s.pt(move || length(metric().pad))
                    .px(move || length(metric().pad))
            },
        )
        .style_when(
            move || card.inline.get() && !card.column.get(),
            move |s| {
                s.flex_1()
                    .py(move || length(metric().row_header))
            },
        )
        .style_when(card.reserve, move |s| {
            s.pe(move || length(DISMISS_RESERVE - metric().row_pad))
        })
        .z_index(PART_Z)
        .child(props.children)
}

/// The props of [`CardTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardTitleProps {
    /// Title text; turns semibold when the card is selected.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// The title of a card.
#[component]
pub fn CardTitle(props: CardTitleProps) -> impl IntoElement {
    let card = use_card("CardTitle");
    let words = props.children;
    effect(move || card.title.set(words.get()));
    let selected = card.selected;
    // 两层叠放:半粗的一层占宽度,换字重时不重排
    let bold = animated_value(if selected.get_untracked() { 1.0 } else { 0.0 });
    let normal = animated_value(if selected.get_untracked() { 0.0 } else { 1.0 });
    effect({
        let (bold, normal) = (bold.clone(), normal.clone());
        move || {
            let on = selected.get();
            fade(&bold, if on { 1.0 } else { 0.0 }, Tier::Fast);
            fade(&normal, if on { 0.0 } else { 1.0 }, Tier::Fast);
        }
    });
    let layer = move |weight: Weight| {
        typed(text(move || words.get()), TextRole::Subtitle, weight)
            .col_start(1)
            .row_start(1)
            .min_w(px(0.0))
            .truncate()
    };
    view()
        .grid()
        .grid_template_columns(SharedString::from("minmax(0, 1fr)"))
        .col_start(1)
        .min_w(px(0.0))
        .style_when(
            move || card.inline.get(),
            |s| s.my(|| cap_trim(TextRole::Subtitle)),
        )
        .child(
            layer(Weight::SEMIBOLD)
                .bind_opacity(&bold)
                .accessibility_elements_hidden(true),
        )
        .child(layer(Weight::NORMAL).bind_opacity(&normal))
}

/// The props of [`CardDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardDescriptionProps {
    /// Muted supporting text.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Muted text under the title.
#[component]
pub fn CardDescription(props: CardDescriptionProps) -> impl IntoElement {
    typed(
        text("").child(props.children),
        TextRole::Subtitle,
        Weight::NORMAL,
    )
    .col_start(1)
    .min_w(px(0.0))
    .text_color(color(|p| p.muted_foreground))
}

/// The props of [`CardAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardActionProps {
    /// A control, clickable on its own.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Control pinned to the header's top corner.
#[component]
pub fn CardAction(props: CardActionProps) -> impl IntoElement {
    view()
        .col_start(2)
        .row_start(1)
        .row_span(2)
        .self_start()
        .child(props.children)
}

/// The props of [`CardContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardContentProps {
    /// Body below the header.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Body below the header.
#[component]
pub fn CardContent(props: CardContentProps) -> impl IntoElement {
    let card = use_card("CardContent");
    let metric = move || metrics(card.size.get());
    view()
        .flex_col()
        .gap(move || length(metric().space))
        .col_start(2)
        .row_start(3)
        .style_when(
            move || !card.inline.get(),
            move |s| {
                s.pt(move || length(metric().space))
                    .px(move || length(metric().pad))
            },
        )
        .style_when(card.column, move |s| {
            s.mt(move || length(metric().column_gap))
        })
        .z_index(PART_Z)
        .child(props.children)
}

/// The props of [`CardFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardFooterProps {
    /// Actions.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Actions: at the end of an inline row, under the content otherwise.
#[component]
pub fn CardFooter(props: CardFooterProps) -> impl IntoElement {
    let card = use_card("CardFooter");
    let metric = move || metrics(card.size.get());
    view()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .col_start(2)
        .row_start(4)
        .style_when(
            move || !card.inline.get() || card.column.get(),
            |s| s.flex_wrap(),
        )
        .style_when(
            move || !card.inline.get(),
            move |s| {
                s.pt(move || length(metric().space))
                    .px(move || length(metric().pad))
            },
        )
        .style_when(card.column, move |s| {
            s.mt(move || length(metric().column_gap))
        })
        .style_when(
            move || card.inline.get() && !card.column.get(),
            move |s| {
                s.flex_shrink_0().ms(auto()).style_when(
                    move || card.dismissible.get(),
                    move |s| s.me(move || length(DISMISS_RESERVE - metric().row_pad)),
                )
            },
        )
        .z_index(PART_Z)
        .child(props.children)
}

/// The props of [`CardMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardMediaProps {
    /// Icon in a 32px tinted tile. Ignored when `logo` is set.
    pub icon: Prop<Option<Slot>>,
    /// Image, or two images drawn as a connected pair.
    #[prop(default)]
    pub logo: Prop<CardLogo>,
    /// Alternative text for the logo.
    #[prop(default)]
    pub logo_alt: Prop<SharedString>,
    /// Logo side length in px.
    #[prop(default = 22.0)]
    pub size: Prop<f64>,
    /// Tints the icon tile with the accent color, only on cards without a hover fill.
    #[prop(default)]
    pub accent: Prop<bool>,
}

/// 浅色图不和页面糊在一起的内描边,不占布局:浅色下纯黑、深色下纯白,10%。
fn inner_line<S: Styled>(styled: S) -> S {
    styled
        .outline(px(1.0))
        .outline_color(|| -> AdaptiveColor {
            rgba(if is_dark() { 0xFFFF_FF1A } else { 0x0000_001A }).into()
        })
        .outline_offset(px(-1.0))
}

/// An icon tile, a logo or a pair of logos.
#[component]
pub fn CardMedia(props: CardMediaProps) -> impl IntoElement {
    let card = use_card("CardMedia");
    let in_header = use_context::<InHeader>().is_some();
    let metric = move || metrics(card.size.get());
    // `icon` slot 的内容看不到 `when` 内部的 context,要给在组件一级。
    icon_size_scope(move || metric().media_icon);
    let group = use_context::<GroupContext>();
    let tile = group.map(|g| (g.separated, g.border));
    let logos = props.logo;
    let has_logo = move || !logos.get().0.is_empty();
    let accent = move || props.accent.get() && !card.hoverable.get();
    let picture = move |index: usize, alt: bool| {
        inner_line(
            image(move || {
                logos
                    .get()
                    .0
                    .get(index)
                    .cloned()
                    .unwrap_or_else(|| ImageSrc::from(""))
            })
            .size(move || length(props.size.get() as f32))
            .flex_shrink_0()
            .object_fit(ResizeMode::Contain)
            .rounded(radius(|r| r.item))
            .label(move || {
                if alt {
                    props.logo_alt.get()
                } else {
                    SharedString::default()
                }
            }),
        )
    };
    view()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .col_start(1)
        .style_when(move || in_header, |s| s.self_start().mb(px(8.0)))
        .style_when(
            move || !in_header && card.inline.get(),
            move |s| {
                s.ms(move || {
                    // 行首图标离卡片边 14(分离且描边时 13)
                    let framed = tile.is_some_and(|(separated, border)| {
                        separated.get() && border.get() == CardBorder::Outlined
                    });
                    length(if framed { 13.0 } else { 14.0 } - metric().row_pad)
                })
            },
        )
        .child(when(
            move || !has_logo(),
            move || {
                view()
                    .size(px(32.0))
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(radius(|r| r.item))
                    .bg(move || -> AdaptiveColor {
                        let p = palette();
                        rgba(if accent() {
                            alpha(p.accent, 0.16)
                        } else {
                            p.hover
                        })
                        .into()
                    })
                    .text_color(move || -> AdaptiveColor {
                        let p = palette();
                        rgba(if accent() {
                            p.accent
                        } else {
                            p.muted_foreground
                        })
                        .into()
                    })
                    .accessibility_elements_hidden(true)
                    .child(props.icon.place(|place| place))
            },
        ))
        .child(when(has_logo, move || {
            view()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(picture(0, true))
                .child(when(
                    move || logos.get().0.len() > 1,
                    move || {
                        view()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(view().w(px(8.0)).h(px(1.0)).bg(color(|p| p.border)))
                            .child(picture(1, false))
                    },
                ))
        }))
}

/// The props of [`CardImage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardImageProps {
    /// Image. 16:9 banner when stacked, 160px square when inline.
    pub src: Prop<Option<ImageSrc>>,
    /// Alternative text.
    #[prop(default)]
    pub alt: Prop<SharedString>,
}

/// The picture of a card.
#[component]
pub fn CardImage(props: CardImageProps) -> impl IntoElement {
    let card = use_card("CardImage");
    card.images.update(|count| *count += 1);
    let images = card.images;
    cleanup(move || {
        if images.try_get().is_some() {
            images.update(|count| *count -= 1);
        }
    });
    inner_line(
        image(move || props.src.get().unwrap_or_else(|| ImageSrc::from("")))
            .object_fit(ResizeMode::Cover)
            .label(move || props.alt.get())
            .rounded(px(2.0))
            .col_start(1)
            .row_start(1)
            .row_span(5),
    )
    .style_when(
        move || !card.inline.get(),
        |s| s.w_full().aspect_ratio(16.0 / 9.0),
    )
    .style_when(card.inline, |s| s.flex_shrink_0().size(px(IMAGE_SIDE)))
}

/// The props of [`CardFeature`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardFeatureProps {
    /// Icon before the text.
    pub icon: Prop<Option<Slot>>,
    /// Feature name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// One or two lines under the title.
    #[prop(default)]
    pub description: Prop<SharedString>,
}

/// One feature: icon, name and a short note.
#[component]
pub fn CardFeature(props: CardFeatureProps) -> impl IntoElement {
    let card = use_card("CardFeature");
    let metric = move || metrics(card.size.get());
    // 与 `CardMedia` 相同:slot 的内容看不到 `when` 内部的 context。
    icon_size_scope(move || metric().feature_icon);
    view()
        .flex_row()
        .items_start()
        .gap(move || length(metric().feature_gap))
        .child(when(
            move || props.icon.get().is_some(),
            move || {
                view()
                    .flex_shrink_0()
                    .mt(px(2.0))
                    .text_color(color(|p| p.muted_foreground))
                    .accessibility_elements_hidden(true)
                    .child(props.icon.place(|place| place))
            },
        ))
        .child(
            view()
                .flex_col()
                .gap(px(2.0))
                .min_w(px(0.0))
                .flex_shrink(1.0)
                .child(
                    typed(
                        text(move || props.title.get()),
                        TextRole::Body,
                        Weight::SEMIBOLD,
                    )
                    .my(|| cap_trim(TextRole::Body))
                    .text_color(color(|p| p.foreground)),
                )
                .child(
                    typed(
                        text(move || props.description.get()),
                        TextRole::Caption,
                        Weight::NORMAL,
                    )
                    .text_color(color(|p| p.muted_foreground)),
                ),
        )
}

/// The props of [`CardButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CardButtonProps {
    /// Visual style.
    #[prop(default)]
    pub variant: Prop<CardButtonVariant>,
    /// Renders a link. Whether it is a link is read once.
    pub href: Prop<Option<SharedString>>,
    /// Opens in a new tab and adds an outward arrow.
    #[prop(default)]
    pub external: Prop<bool>,
    /// Icon beside the label.
    pub icon: Prop<Option<Slot>>,
    /// Icon side. Defaults to end when external, else start.
    pub icon_position: Prop<Option<CardIconPosition>>,
    /// Disables the button (not links).
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`CardButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CardButtonEvent {
    /// Click, Enter or Space.
    Click,
}

fn button_fill(variant: CardButtonVariant, p: &Palette, pressed: bool, hovered: bool) -> u32 {
    match variant {
        CardButtonVariant::Primary if pressed => alpha(p.foreground, 0.8),
        CardButtonVariant::Primary if hovered => alpha(p.foreground, 0.9),
        CardButtonVariant::Primary => p.foreground,
        CardButtonVariant::Secondary if !pressed && hovered => alpha(p.neutral, 0.8),
        CardButtonVariant::Secondary => p.neutral,
        CardButtonVariant::Ghost if pressed => p.active,
        CardButtonVariant::Ghost if hovered => p.hover,
        CardButtonVariant::Ghost | CardButtonVariant::Link => 0,
    }
}

#[derive(Clone, Copy)]
struct ButtonLook {
    hovered: Signal<bool>,
    pressing: Press,
}

/// Small action inside a card; only its color changes on hover and press.
#[component]
pub fn CardButton(props: CardButtonProps, cx: Scope<CardButtonEvent>) -> impl IntoElement {
    let size = use_context::<CardContext>().map(|card| card.size);
    let size = scope_size(move || size.map(|size| size.get()));
    icon_size_scope(move || metrics(size()).button_icon);
    let stroke = stroke_scope();
    let look = ButtonLook {
        hovered: signal(false),
        pressing: press(),
    };
    let ButtonLook { hovered, pressing } = look;
    let disabled = props.disabled;
    effect(move || {
        let width = if hovered.get() { 2.0 } else { STROKE_WIDTH };
        fade(&stroke, width, Tier::Fast);
    });
    let click = move || cx.emit(CardButtonEvent::Click);

    if props.href.get_untracked().is_some() {
        let variant = props.variant;
        let root = base_link()
            .href(move || props.href.get())
            .on_press(click)
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .focus_visible(button_ring)
            // 链接没有按下和抬起事件,按下色写在按压态样式里
            .active(move |s| {
                s.bg(move || -> AdaptiveColor {
                    rgba(button_fill(variant.get(), &palette(), true, true)).into()
                })
                .text_color(move || -> AdaptiveColor {
                    let p = palette();
                    rgba(if variant.get() == CardButtonVariant::Primary {
                        p.background
                    } else {
                        p.foreground
                    })
                    .into()
                })
            });
        return dress_button(root, &props, look).into_element();
    }
    let root = base_button()
        .focus_visible(button_ring)
        .disabled(move || disabled.get())
        .on_press(click)
        .on_press_down(move || pressing.down())
        .on_press_up(move || pressing.release())
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .style_when(
            move || disabled.get(),
            |s| s.opacity(0.5).pointer_events(PointerEvents::None),
        );
    dress_button(root, &props, look).into_element()
}

fn button_ring(style: nsh_core::element::StyleRefinement) -> nsh_core::element::StyleRefinement {
    style
        .outline(px(1.0))
        .outline_color(color(|p| p.focus_ring))
        .outline_offset(px(0.0))
}

fn dress_button<V: Styled + ParentElement>(
    root: V,
    props: &CardButtonProps,
    look: ButtonLook,
) -> V {
    let ButtonLook { hovered, pressing } = look;
    let (variant, external, icon, position, children) = (
        props.variant,
        props.external,
        props.icon,
        props.icon_position,
        props.children,
    );
    let link = move || variant.get() == CardButtonVariant::Link;
    let side = move || {
        position.get().unwrap_or(if external.get() {
            CardIconPosition::End
        } else {
            CardIconPosition::Start
        })
    };
    let icon_at = move |at: CardIconPosition| {
        when(
            move || icon.get().is_some() && side() == at,
            move || {
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .child(icon.place(|place| place))
            },
        )
    };
    let ink = move || -> AdaptiveColor {
        let p = palette();
        rgba(match variant.get() {
            CardButtonVariant::Primary => p.background,
            CardButtonVariant::Ghost if !hovered.get() && !pressing.pressed() => {
                p.muted_foreground
            }
            _ => p.foreground,
        })
        .into()
    };
    color_transition(root)
        .relative()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .style_when(move || !link(), |s| s.h(px(28.0)).px(px(10.0)))
        .rounded(radius(|r| r.control))
        .cursor(Cursor::Pointer)
        .bg(move || -> AdaptiveColor {
            rgba(button_fill(
                variant.get(),
                &palette(),
                pressing.pressed(),
                hovered.get(),
            ))
            .into()
        })
        .text_color(ink)
        .child(icon_at(CardIconPosition::Start))
        .child(
            typed(text("").child(children), TextRole::Caption, Weight::NORMAL)
                .whitespace_nowrap()
                .style_when(
                    move || link() && (hovered.get() || pressing.pressed()),
                    |s| s.underline(),
                ),
        )
        .child(icon_at(CardIconPosition::End))
        .child(when(
            move || external.get(),
            || {
                // 指向外侧:右上,RTL 下镜像为左上
                view()
                    .flex_shrink_0()
                    .accessibility_elements_hidden(true)
                    .child(
                        glyph_with(Glyph::ArrowRight, Some(13.0), None)
                            .rotate(deg(-45.0))
                            .style_when(layout_rtl, |s| s.rotate(deg(-135.0))),
                    )
            },
        ))
}
