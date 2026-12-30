//! 状态横幅与确认条。手感记录见 `components/banner/craft.md`;进退场在
//! [`reveal`],操作按钮就是紧凑尺寸的 [`Button`](crate::button::Button)。

use std::rc::Rc;

use nsh_base::button as base_button;
use nsh_core::canvas::{LineCap, LineJoin};
use nsh_core::element::{CanvasView, Painter};
use nsh_core::prelude::*;

use crate::button::{ButtonSize, ButtonVariant, button};
use crate::glyphs::{Glyph, glyph, icon_size_scope};
use crate::primitives::{Tier, color_transition, fade, reveal, travel};
use crate::theme::{Size, color, palette, radius, scope_size, sizes};
use crate::tokens::{self, FontWeight as Weight, Palette};
use crate::typography::{TextRole, typed};

/// banner 内容框窄于它时操作区换到文字下方。
const NARROW: f32 = 384.0;
/// 操作按钮与 ✕ 的边长、结果行的高度。
const CONTROL: f32 = 28.0;
/// 高对比度时状态色在填充里的占比;`default` 用灰,同比例下显得深。
const HIGH_FILL: f32 = 0.12;
const HIGH_FILL_DEFAULT: f32 = 0.08;

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum BannerStatus {
    #[default]
    Default,
    Info,
    Success,
    Warning,
    Error,
}

impl BannerStatus {
    fn tone(self, p: &Palette) -> u32 {
        match self {
            BannerStatus::Default => p.foreground,
            BannerStatus::Info => p.info,
            BannerStatus::Success => p.success,
            BannerStatus::Warning => p.warning,
            BannerStatus::Error => p.destructive,
        }
    }

    fn role(self) -> AccessibilityRole {
        match self {
            BannerStatus::Warning | BannerStatus::Error => AccessibilityRole::Alert,
            _ => AccessibilityRole::Status,
        }
    }

    /// 实心图形的形状与记号;`default` 用描边 info。
    fn art(self) -> Option<(&'static str, &'static [&'static str])> {
        const DISC: &str = "M22.5 12a10.5 10.5 0 1 1-21 0 10.5 10.5 0 0 1 21 0z";
        match self {
            BannerStatus::Default => None,
            BannerStatus::Info => Some((DISC, &["M12 16.5v-5", "M12 7.5h.01"])),
            BannerStatus::Success => Some((DISC, &["M8.5 12.25L11 14.75l4.5-5"])),
            BannerStatus::Error => Some((DISC, &["M12 7.5v5", "M12 16.5h.01"])),
            BannerStatus::Warning => Some((
                "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z",
                &["M12 9.5V13", "M12 17h.01"],
            )),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum BannerContrast {
    #[default]
    Low,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum BannerVariant {
    #[default]
    Inline,
    Fixed,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum BannerActionVariant {
    Primary,
    #[default]
    Secondary,
    Ghost,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum ConfirmationState {
    #[default]
    Requested,
    Approved,
    Denied,
}

struct Metrics {
    pad: f32,
    icon_box: f32,
    icon: f32,
    icon_gap: f32,
    actions_gap: f32,
    below_gap: f32,
    pull: f32,
    close_icon: f32,
    close_gap: f32,
}

fn metrics(size: Size) -> &'static Metrics {
    match size {
        Size::Default => &Metrics {
            pad: 16.0,
            icon_box: 20.0,
            icon: 20.0,
            icon_gap: 12.0,
            actions_gap: 12.0,
            below_gap: 8.0,
            pull: -4.0,
            close_icon: 15.0,
            close_gap: 8.0,
        },
        Size::Compact => &Metrics {
            pad: 12.0,
            icon_box: 18.0,
            icon: 16.0,
            icon_gap: 10.0,
            actions_gap: 10.0,
            below_gap: 6.0,
            pull: -5.0,
            close_icon: 13.0,
            close_gap: 6.0,
        },
    }
}

fn length(value: f32) -> Length {
    px(value).into()
}

fn alpha(color: u32, factor: f32) -> u32 {
    (color & !0xFF) | ((color & 0xFF) as f32 * factor).round() as u32
}

/// 横幅部件共用的状态。
#[derive(Clone, Copy)]
struct BannerContext {
    size: Memo<Size>,
    /// 挂着的 `BannerDescription` 个数。
    described: Signal<u32>,
    narrow: Signal<bool>,
    /// 操作区在文字下方。
    below: Memo<bool>,
}

fn banner_context(size: impl Fn() -> Size + 'static) -> BannerContext {
    let size = computed(size);
    // 图标边长要给在组件一级:`icon` slot 的内容看不到组件内部区域的 context
    icon_size_scope(move || metrics(size.get()).icon);
    let described = signal(0u32);
    let narrow = signal(false);
    BannerContext {
        size,
        described,
        narrow,
        below: computed(move || described.get() > 0 || narrow.get()),
    }
}

/// 图标盒之外的部件改回控件的图标尺寸。
fn control_icon_size() {
    icon_size_scope(|| sizes(None).icon);
}

fn use_banner(part: &str) -> BannerContext {
    use_context::<BannerContext>().unwrap_or_else(|| panic!("{part} 要放在 <Banner> 里"))
}

/// 实心状态图形:形状填状态色,记号用背景色描。
fn status_art(status: impl Fn() -> BannerStatus + 'static, side: impl Fn() -> f32 + Copy + 'static) -> CanvasView {
    canvas(move || {
        let p = palette();
        let status = status();
        let scale = side() / 24.0;
        let tone = rgba(status.tone(&p));
        let ink = rgba(p.background);
        let mut painter = Painter::new()
            .scale(scale, scale)
            .line_cap(LineCap::Round)
            .line_join(LineJoin::Round);
        if let Some((shape, marks)) = status.art() {
            painter = painter.fill_style(tone).fill_svg(shape);
            if status == BannerStatus::Warning {
                painter = painter.stroke_style(tone).line_width(1.5).stroke_svg(shape);
            }
            painter = painter.stroke_style(ink).line_width(2.25);
            for mark in marks {
                painter = painter.stroke_svg(mark);
            }
        }
        painter
    })
    .size(move || length(side()))
    .flex_shrink_0()
}

/// 图标盒:传了 `icon` 用它,否则按状态画。
fn icon_cell(
    context: BannerContext,
    status: Prop<BannerStatus>,
    icon: Prop<Option<Slot>>,
) -> View {
    let metric = move || metrics(context.size.get());
    view()
        .col_start(1)
        .row_start(1)
        .flex_row()
        .items_center()
        .h(move || length(metric().icon_box))
        .me(move || length(metric().icon_gap))
        .text_color(move || -> AdaptiveColor { rgba(status.get().tone(&palette())).into() })
        .accessibility_elements_hidden(true)
        .child(when(
            move || icon.get().is_none(),
            move || {
                view()
                    .child(when(
                        move || status.get() == BannerStatus::Default,
                        || glyph(Glyph::Info),
                    ))
                    .child(when(
                        move || status.get() != BannerStatus::Default,
                        move || status_art(move || status.get(), move || metric().icon),
                    ))
            },
        ))
        .child(icon.place(|place| place.flex_shrink_0()))
}

/// 标题与描述的公共样式。
fn words(children: Prop<Children>, weight: Weight) -> Text {
    typed(text("").child(children), TextRole::Subtitle, weight)
        .col_start(2)
        .min_w(px(0.0))
        .text_color(color(|p| p.foreground))
}

/// 操作区:同行时靠末端并按书写倒序(primary 最靠边),换到下方时按书写顺序。
fn actions_cell(context: BannerContext) -> View {
    let metric = move || metrics(context.size.get());
    let below = context.below;
    view()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .style_when(below, move |s| {
            s.col_start(2)
                .row_start(3)
                .flex_row()
                .mt(move || length(metric().below_gap))
        })
        .style_when(
            move || !below.get(),
            move |s| {
                s.col_start(3)
                    .row_start(1)
                    .flex_row_reverse()
                    .my(move || length(metric().pull))
                    .ms(move || length(metric().actions_gap))
            },
        )
}

/// 横幅本体:四列网格,间距用子元素外边距,缺部件时不留空。
fn surface(
    context: BannerContext,
    status: Prop<BannerStatus>,
    contrast: Prop<BannerContrast>,
    fixed: impl Fn() -> bool + Copy + 'static,
) -> View {
    let metric = move || metrics(context.size.get());
    let fill = move || -> AdaptiveColor {
        let p = palette();
        rgba(match contrast.get() {
            BannerContrast::Low => p.hover,
            BannerContrast::High => {
                let share = if status.get() == BannerStatus::Default {
                    HIGH_FILL_DEFAULT
                } else {
                    HIGH_FILL
                };
                alpha(status.get().tone(&p), share)
            }
        })
        .into()
    };
    let measure = move |bounds: &Bounds<Points>| {
        let narrow = bounds.size.width.0 - 2.0 * metric().pad < NARROW;
        if narrow != context.narrow.get_untracked() {
            context.narrow.set(narrow);
        }
    };
    view()
        .relative()
        .grid()
        .grid_template_columns(SharedString::from("auto minmax(0, 1fr) auto auto"))
        .p(move || length(metric().pad))
        .rounded(move || -> Length {
            if fixed() {
                px(0.0).into()
            } else {
                radius(|r| r.container)()
            }
        })
        .style_when(
            move || context.described.get() > 0,
            |s| s.items_start(),
        )
        .style_when(
            move || context.described.get() == 0,
            |s| s.items_center(),
        )
        // 通栏先铺不透明底色,下面滚动的内容不透出来
        .style_when(fixed, |s| s.bg(color(|p| p.background)))
        .on_layout(measure)
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(move || -> Length {
                    if fixed() {
                        px(0.0).into()
                    } else {
                        radius(|r| r.container)()
                    }
                })
                .bg(fill),
        )
}

/// The props of [`Banner`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerProps {
    /// Sets the color and icon.
    #[prop(default)]
    pub status: Prop<BannerStatus>,
    /// `low` colors only the icon; `high` washes the banner in the status color.
    #[prop(default)]
    pub contrast: Prop<BannerContrast>,
    /// `fixed` is an edge-to-edge bar that sticks to the top.
    #[prop(default)]
    pub variant: Prop<BannerVariant>,
    /// Replaces the status icon.
    pub icon: Prop<Option<Slot>>,
    /// Shows a close button.
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Accessible name of the close button.
    #[prop(default = "Dismiss".into())]
    pub dismiss_label: Prop<SharedString>,
    /// Controlled visibility.
    pub open: Prop<Option<bool>>,
    /// Initial visibility when uncontrolled.
    #[prop(default = true)]
    pub default_open: Prop<bool>,
    /// 28px actions either way; omitted, follows the surrounding size setting.
    #[prop(default)]
    pub size: Prop<Option<Size>>,
    /// Defaults to `alert` for warning and error, `status` otherwise.
    pub role: Prop<Option<AccessibilityRole>>,
    /// `BannerTitle`, `BannerDescription` and `BannerActions`.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`Banner`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BannerEvent {
    /// The banner asks to close.
    OpenChange(bool),
    /// The close button was pressed.
    Dismiss,
}

/// Status message with a colored icon, a title, an optional description and actions.
#[component]
pub fn Banner(props: BannerProps, cx: Scope<BannerEvent>) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let context = banner_context(size);
    provide_context(context);
    let inner = signal(props.default_open.get_untracked());
    let open = move || props.open.get().unwrap_or_else(|| inner.get());
    let fixed = move || props.variant.get() == BannerVariant::Fixed;
    let dismiss = move || {
        cx.emit(BannerEvent::Dismiss);
        if props.open.get_untracked().is_none() {
            inner.set(false);
        }
        cx.emit(BannerEvent::OpenChange(false));
    };
    let metric = move || metrics(context.size.get());

    view()
        .w_full()
        .flex_shrink_0()
        .style_when(fixed, |s| s.sticky().top(px(0.0)).z_index(tokens::Z_STICKY))
        .child(reveal(open, fixed, move || {
            surface(context, props.status, props.contrast, fixed)
                .role(move || props.role.get().unwrap_or_else(|| props.status.get().role()))
                .child(icon_cell(context, props.status, props.icon))
                .child(props.children)
                .child(when(
                    move || props.dismissible.get(),
                    move || {
                        icon_size_scope(move || metric().close_icon);
                        // 只用于外边距和定位;按钮本身是内建组件
                        view()
                            .col_start(4)
                            .row_start(1)
                            .my(move || length(metric().pull))
                            .ms(move || length(metric().close_gap))
                            .me(px(-6.0))
                            .child(dismiss_button(props.dismiss_label, dismiss))
                    },
                ))
        }))
}

fn dismiss_button(label: Prop<SharedString>, on_press: impl Fn() + 'static) -> impl IntoElement {
    let hovered = signal(false);
    color_transition(
        base_button()
            .accessibility_label(move || Some(label.get()))
            .on_press(on_press)
            .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
            .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
            .size(px(CONTROL))
            .items_center()
            .justify_center()
            .rounded(radius(|r| r.control))
            .cursor(Cursor::Pointer)
            .focus_visible(|s| {
                s.outline(px(1.0))
                    .outline_color(color(|p| p.focus_ring))
                    .outline_offset(px(0.0))
            }),
    )
    .bg(move || -> AdaptiveColor {
        rgba(if hovered.get() { palette().hover } else { 0 }).into()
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

/// The props of [`BannerTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerTitleProps {
    /// The message.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The message of a banner.
#[component]
pub fn BannerTitle(props: BannerTitleProps) -> impl IntoElement {
    control_icon_size();
    words(props.children, Weight::SEMIBOLD).row_start(1)
}

/// The props of [`BannerDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerDescriptionProps {
    /// Text under the title.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// Text under the title; moves the actions below the text.
#[component]
pub fn BannerDescription(props: BannerDescriptionProps) -> impl IntoElement {
    control_icon_size();
    let described = use_banner("BannerDescription").described;
    described.update(|count| *count += 1);
    cleanup(move || {
        if described.try_get().is_some() {
            described.update(|count| *count -= 1);
        }
    });
    words(props.children, Weight::NORMAL).row_start(2).mt(px(2.0))
}

/// The props of [`BannerActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerActionsProps {
    /// Up to three `BannerAction`. Write the primary one first.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The actions of a banner.
#[component]
pub fn BannerActions(props: BannerActionsProps) -> impl IntoElement {
    control_icon_size();
    actions_cell(use_banner("BannerActions")).child(props.children)
}

/// The props of [`BannerAction`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BannerActionProps {
    /// Button style.
    #[prop(default)]
    pub variant: Prop<BannerActionVariant>,
    /// Renders a link.
    pub href: Prop<Option<SharedString>>,
    /// Shows a spinner, as on `Button`.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Disables the action.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Icon before the label.
    pub leading_icon: Prop<Option<Slot>>,
    /// Icon after the label.
    pub trailing_icon: Prop<Option<Slot>>,
    /// Label.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`BannerAction`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BannerActionEvent {
    /// Click, Enter or Space.
    Click,
}

/// An action of a banner: a compact button.
#[component]
pub fn BannerAction(props: BannerActionProps, cx: Scope<BannerActionEvent>) -> impl IntoElement {
    let variant = move || match props.variant.get() {
        BannerActionVariant::Primary => ButtonVariant::Primary,
        BannerActionVariant::Secondary => ButtonVariant::Secondary,
        BannerActionVariant::Ghost => ButtonVariant::Ghost,
    };
    let ghost = move || props.variant.get() == BannerActionVariant::Ghost;
    button()
        .variant(variant)
        .size(Some(ButtonSize::Compact))
        .href(props.href)
        .loading(props.loading)
        .disabled(props.disabled)
        .on_click(move || cx.emit(BannerActionEvent::Click))
        .child(
            view()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                // ghost 的文字用 foreground,不是 Button 默认的弱化色
                .style_when(ghost, |s| s.text_color(color(|p| p.foreground)))
                .child(props.leading_icon.place(|place| place.flex_shrink_0()))
                .child(text("").whitespace_nowrap().child(props.children))
                .child(props.trailing_icon.place(|place| place.flex_shrink_0())),
        )
}

/// The props of [`Confirmation`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ConfirmationProps {
    /// A question that Approve and Deny answer.
    pub title: Prop<SharedString>,
    /// What approving does.
    pub description: Prop<Option<SharedString>>,
    /// Icon naming the action, instead of the info icon.
    pub icon: Prop<Option<Slot>>,
    /// `requested` shows the buttons; the others show the answer in the same place.
    #[prop(default)]
    pub state: Prop<ConfirmationState>,
    /// Primary button label.
    #[prop(default = "Approve".into())]
    pub approve_label: Prop<SharedString>,
    /// Ghost button label.
    #[prop(default = "Deny".into())]
    pub deny_label: Prop<SharedString>,
    /// Shown once approved.
    #[prop(default = "Approved".into())]
    pub approved_label: Prop<SharedString>,
    /// Shown once denied.
    #[prop(default = "Denied".into())]
    pub denied_label: Prop<SharedString>,
    /// As on `Banner`.
    #[prop(default)]
    pub status: Prop<BannerStatus>,
    /// As on `Banner`.
    #[prop(default)]
    pub contrast: Prop<BannerContrast>,
    /// Omitted, follows the surrounding size setting.
    #[prop(default)]
    pub size: Prop<Option<Size>>,
}

/// The events of a [`Confirmation`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConfirmationEvent {
    /// Approve was pressed.
    Approve,
    /// Deny was pressed.
    Deny,
}

/// A yes or no question; the answer replaces the buttons without changing the height.
#[component]
pub fn Confirmation(props: ConfirmationProps, cx: Scope<ConfirmationEvent>) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let context = banner_context(size);
    let described = move || props.description.get().is_some_and(|text| !text.is_empty());
    effect(move || context.described.set(u32::from(described())));
    let state = props.state;
    let answer = computed(move || match state.get() {
        ConfirmationState::Requested => SharedString::default(),
        ConfirmationState::Approved => props.approved_label.get(),
        ConfirmationState::Denied => props.denied_label.get(),
    });
    let requested = computed(move || state.get() == ConfirmationState::Requested);
    // 只有亲眼见过提问的结果才播进场;一挂上就已回答的直接显示
    let asked = signal(requested.get_untracked());
    effect(move || {
        if requested.get() {
            asked.set(true);
        }
    });
    let action = move |variant: ButtonVariant,
                       label: Prop<SharedString>,
                       event: ConfirmationEvent| {
        let event = Rc::new(event);
        button()
            .variant(variant)
            .size(Some(ButtonSize::Compact))
            .on_click(move || cx.emit((*event).clone()))
            .child(
                text(move || label.get())
                    .whitespace_nowrap()
                    .style_when(
                        move || variant == ButtonVariant::Ghost,
                        |s| s.text_color(color(|p| p.foreground)),
                    ),
            )
    };

    surface(context, props.status, props.contrast, || false)
        .w_full()
        .role(AccessibilityRole::Group)
        .optional_label(move || Some(props.title.get()))
        .child(icon_cell(context, props.status, props.icon))
        .child(
            typed(text(move || props.title.get()), TextRole::Subtitle, Weight::SEMIBOLD)
                .col_start(2)
                .row_start(1)
                .min_w(px(0.0))
                .text_color(color(|p| p.foreground)),
        )
        .child(when(described, move || {
            typed(
                text(move || props.description.get().unwrap_or_default()),
                TextRole::Subtitle,
                Weight::NORMAL,
            )
            .col_start(2)
            .row_start(2)
            .mt(px(2.0))
            .min_w(px(0.0))
            .text_color(color(|p| p.foreground))
        }))
        .child(
            actions_cell(context)
                .child(when(requested, move || {
                    action(
                        ButtonVariant::Primary,
                        props.approve_label,
                        ConfirmationEvent::Approve,
                    )
                }))
                .child(when(requested, move || {
                    action(ButtonVariant::Ghost, props.deny_label, ConfirmationEvent::Deny)
                }))
                .child(when(
                    move || !requested.get(),
                    move || result(asked, state, answer),
                )),
        )
        // 一直挂着,结果出现时写入文字,读屏只播报一次
        .child(
            text(answer)
                .role(AccessibilityRole::Status)
                .absolute()
                .size(px(1.0))
                .overflow_hidden()
                .opacity(0.0),
        )
}

/// 回答之后按钮当帧换成结果,高度与按钮相同。
fn result(
    asked: Signal<bool>,
    state: Prop<ConfirmationState>,
    answer: Memo<SharedString>,
) -> impl IntoElement {
    let appear = asked.get_untracked();
    let opacity = animated_value(if appear { 0.0 } else { 1.0 });
    let scale = animated_value(if appear { 0.96 } else { 1.0 });
    if appear {
        fade(&opacity, 1.0, Tier::Fast);
        travel(&scale, 1.0, Tier::Fast);
    }
    icon_size_scope(|| 14.0);
    view()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .h(px(CONTROL))
        .bind_opacity(&opacity)
        .bind_transform(nsh_core::TransformKind::Scale, &scale)
        .accessibility_elements_hidden(true)
        .text_color(color(|p| p.foreground))
        .child(when(
            move || state.get() == ConfirmationState::Approved,
            || glyph(Glyph::Check),
        ))
        .child(when(
            move || state.get() == ConfirmationState::Denied,
            || glyph(Glyph::Close),
        ))
        .child(typed(text(answer), TextRole::Body, Weight::NORMAL))
}
