//! `Banner` 与 `Confirmation`。手感记录见 `components/banner/craft.md`。
//!
//! 两个进度驱动全部样式:行打开比例(占位高度)与横幅显示度(不透明度和缩放),同一帧算出。
//! gpui 不能缩放整棵子树:缩放只作用在底色层,内容原地淡入淡出。

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::{Button as BaseButton, LogicalStyledExt as _, MotionReveal};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, Bounds, ClickEvent, Element, ElementId, FocusHandle, GlobalElementId,
    InspectorElementId, InteractiveElement as _, IntoElement, LayoutId, MouseButton,
    ParentElement as _, Pixels, Refineable as _, RenderOnce, Role, SharedString,
    StatefulInteractiveElement as _, Style, StyleRefinement, Styled, TransformationMatrix, Window,
    canvas, div, point, px, relative,
};
use web_time::Instant;

use crate::button::{Button, ButtonIcon, ButtonSize, ButtonVariant};
use crate::card::part_id;
use crate::glyphs::{Glyph, STROKE_WIDTH, glyph};
use crate::primitives::{TextExt as _, TextRole, Tier, Tween, Weight, ease, presence, translate};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, focus_ring, resolve_size, scoped};
use crate::tokens::{Curve, EASE_EXIT, Spring, Timing};

/// 容器内容框窄于它时,操作换到文字下方。
const NARROW: f32 = 384.0;
/// 显示度不超过它时横幅不接收点击。
const CLICKABLE: f32 = 0.5;
/// 移走焦点时最多按几次 Tab。
const FOCUS_STEPS: usize = 32;

/// 状态,决定图标与颜色。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerStatus {
    #[default]
    Default,
    Info,
    Success,
    Warning,
    Error,
}

/// 填充的浓淡。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerContrast {
    /// 中性填充,只有图标带色。
    #[default]
    Low,
    /// 状态色浅底。
    High,
}

/// 形态。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BannerVariant {
    /// 圆角条,出现时从上沿放大。
    #[default]
    Inline,
    /// 通栏,随占位行滑下。
    Fixed,
}

/// `Confirmation` 的状态。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConfirmationState {
    #[default]
    Requested,
    Approved,
    Denied,
}

/// 出现时的时序。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BannerAppear {
    /// 占位高度。
    pub row: Timing,
    /// 横幅本体(只用于 inline)。
    pub banner: Timing,
    /// 横幅本体比行晚多久开始。
    pub delay: Duration,
    pub from_scale: f32,
}

/// 关闭时的时序。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BannerDismiss {
    /// 占位高度。
    pub row: Timing,
    /// 行收到这个比例时横幅已经看不见,最大按 0.99 处理。
    pub shrink_to: f32,
}

/// 横幅的出现与关闭;动画开始时读取,中途改不重启。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BannerMotion {
    pub appear: BannerAppear,
    pub dismiss: BannerDismiss,
}

/// 默认的进退场。
pub const BANNER_MOTION: BannerMotion = BannerMotion {
    appear: BannerAppear {
        row: Timing::BANNER_OPEN,
        banner: Timing {
            duration: Spring::SLOW.duration,
            curve: Curve::Spring {
                bounce: Spring::SLOW.bounce,
                stiffness: Spring::SLOW.stiffness,
                damping: Spring::SLOW.damping,
            },
        },
        delay: Spring::FAST.duration,
        from_scale: 0.4,
    },
    dismiss: BannerDismiss {
        row: Timing::BANNER_CLOSE,
        shrink_to: 0.6,
    },
};

/// 减少动态效果时只淡入淡出。
const FADE_IN: Timing = Timing {
    duration: Spring::FAST.duration,
    curve: Curve::Bezier(EASE_EXIT),
};
const FADE_OUT: Timing = Timing {
    duration: Spring::FAST.exit,
    curve: Curve::Bezier(EASE_EXIT),
};

type OpenChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Handler = Rc<dyn Fn(&mut Window, &mut App)>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// 状态消息:图标、标题、可选描述和最多三个操作。
///
/// ```ignore
/// Banner::new("update")
///     .status(BannerStatus::Info)
///     .dismissible(true)
///     .child(BannerTitle::new("New components are available"))
/// ```
///
/// `spacing` 代替父级的 `gap`:和占位行一起收放,关闭时下方内容不跳。
#[derive(IntoElement)]
pub struct Banner {
    id: ElementId,
    status: BannerStatus,
    contrast: BannerContrast,
    variant: BannerVariant,
    size: Option<ZxSize>,
    icon: Option<ButtonIcon>,
    dismissible: bool,
    dismiss_label: Option<SharedString>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    on_dismiss: Option<Handler>,
    motion: BannerMotion,
    role: Option<Role>,
    spacing: f32,
    title: Option<SharedString>,
    description: Option<SharedString>,
    actions: Option<BannerActions>,
    /// `Confirmation` 的回答,视觉隐藏,只给读屏。
    announce: Option<SharedString>,
    style: StyleRefinement,
}

impl Banner {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            status: BannerStatus::default(),
            contrast: BannerContrast::default(),
            variant: BannerVariant::default(),
            size: None,
            icon: None,
            dismissible: false,
            dismiss_label: None,
            open: None,
            default_open: true,
            on_open_change: None,
            on_dismiss: None,
            motion: BANNER_MOTION,
            role: None,
            spacing: 0.0,
            title: None,
            description: None,
            actions: None,
            announce: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn status(mut self, status: BannerStatus) -> Self {
        self.status = status;
        self
    }

    pub fn contrast(mut self, contrast: BannerContrast) -> Self {
        self.contrast = contrast;
        self
    }

    pub fn variant(mut self, variant: BannerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// 不传时跟随所在区域的尺寸设置。
    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 替换状态图标,按状态色绘制。
    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// 关闭按钮的可访问名称,默认 `Dismiss`。
    pub fn dismiss_label(mut self, label: impl Into<SharedString>) -> Self {
        self.dismiss_label = Some(label.into());
        self
    }

    /// 受控的显隐。
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// 非受控时的初始显隐,默认显示。
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    /// 整体替换出现和关闭的时序与缩放值。
    pub fn motion(mut self, motion: BannerMotion) -> Self {
        self.motion = motion;
        self
    }

    /// 覆盖默认的读屏角色:`error`、`warning` 是 alert,其余 status。
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    /// 横幅与下方内容的间距,随占位行一起收放。
    pub fn spacing(mut self, spacing: f32) -> Self {
        self.spacing = spacing;
        self
    }

    pub fn child(mut self, part: impl Into<BannerPart>) -> Self {
        match part.into() {
            BannerPart::Title(part) => self.title = Some(part.0),
            BannerPart::Description(part) => self.description = Some(part.0),
            BannerPart::Actions(part) => self.actions = Some(part),
        }
        self
    }
}

impl Styled for Banner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// 横幅的部件。
pub enum BannerPart {
    Title(BannerTitle),
    Description(BannerDescription),
    Actions(BannerActions),
}

impl From<BannerTitle> for BannerPart {
    fn from(part: BannerTitle) -> Self {
        Self::Title(part)
    }
}

impl From<BannerDescription> for BannerPart {
    fn from(part: BannerDescription) -> Self {
        Self::Description(part)
    }
}

impl From<BannerActions> for BannerPart {
    fn from(part: BannerActions) -> Self {
        Self::Actions(part)
    }
}

/// 标题。
pub struct BannerTitle(SharedString);

impl BannerTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}

/// 描述;有它时操作换到文字下方。
pub struct BannerDescription(SharedString);

impl BannerDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self(text.into())
    }
}

/// 操作区。视觉顺序按样式定,Tab 顺序按书写。
#[derive(Default)]
pub struct BannerActions {
    actions: Vec<BannerAction>,
    result: Option<ConfirmationResult>,
}

impl BannerActions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn child(mut self, action: BannerAction) -> Self {
        self.actions.push(action);
        self
    }
}

/// compact 的 `Button`;样式默认 `Secondary`,同时决定排列位置。
pub struct BannerAction {
    id: ElementId,
    variant: ButtonVariant,
    text: SharedString,
    loading: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl BannerAction {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::Secondary,
            text: SharedString::default(),
            loading: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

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

/// 回答之后原位显示的结果。
struct ConfirmationResult {
    approved: bool,
    text: SharedString,
    /// 亲眼见过提问才播进场;一挂上就已回答的直接显示。
    appear: bool,
}

struct Leaving {
    row: f32,
    floor: f32,
    opacity: f32,
    scale: f32,
}

struct BannerState {
    inner: bool,
    last_open: Option<bool>,
    rows: Tween,
    opacity: Tween,
    scale: Tween,
    /// inline 进场:横幅本体到这个时刻才开始。
    delay_until: Option<Instant>,
    /// inline 收起途中横幅跟着行走。
    leaving: Option<Leaving>,
    /// 上一帧量到的横幅高度与是否过窄。
    height: f32,
    narrow: bool,
    dismiss_hovered: bool,
    /// 整条横幅,只用来判断焦点是否在里面。
    root: FocusHandle,
    dismiss: FocusHandle,
}

/// 一帧的进退场状态。
#[derive(Clone, Copy)]
struct Frame {
    rows: f32,
    opacity: f32,
    scale: f32,
    mounted: bool,
    moving: bool,
}

impl BannerState {
    fn advance(
        &mut self,
        open: bool,
        fixed: bool,
        motion: &BannerMotion,
        cx: &App,
    ) -> Frame {
        let reduced = cx.reduce_motion();
        let now = cx.background_executor().now();
        match self.last_open {
            None => {
                let value = if open { 1.0 } else { 0.0 };
                self.rows.snap(value);
                self.opacity.snap(value);
            }
            Some(last) if last != open => {
                if open {
                    self.enter(fixed, &motion.appear, now, reduced, cx);
                } else {
                    self.leave(fixed, &motion.dismiss, reduced, cx);
                }
            }
            Some(_) => {}
        }
        self.last_open = Some(open);

        if self.delay_until.is_some_and(|until| now >= until) {
            self.delay_until = None;
            self.opacity.set(1.0, motion.appear.banner, cx);
            self.scale.set(1.0, motion.appear.banner, cx);
        }
        let rows = self.rows.step(cx);
        if reduced && !open {
            if self.opacity.step(cx) <= 0.0 {
                self.rows.snap(0.0);
            }
        } else if let Some(leaving) = &self.leaving {
            let span = leaving.row - leaving.floor;
            let shown = if span > 0.0 {
                ((rows - leaving.floor) / span).clamp(0.0, 1.0)
            } else {
                0.0
            };
            // 缩放不超过正在收的行:可见高度等于行高,不会被裁。
            self.opacity.snap(leaving.opacity * shown);
            self.scale
                .snap(leaving.scale.min(rows.max(leaving.floor)));
        } else if fixed && !reduced {
            // 通栏不缩放,随行滑下并淡入。
            self.opacity.snap(rows.clamp(0.0, 1.0));
        }
        let rows = self.rows.value();
        let opacity = self.opacity.step(cx);
        let scale = self.scale.step(cx);
        let moving = !self.rows.is_resting()
            || !self.opacity.is_resting()
            || !self.scale.is_resting()
            || self.delay_until.is_some();
        Frame {
            rows,
            opacity,
            scale,
            mounted: open || rows > 0.0,
            moving,
        }
    }

    fn enter(
        &mut self,
        fixed: bool,
        appear: &BannerAppear,
        now: Instant,
        reduced: bool,
        cx: &App,
    ) {
        self.leaving = None;
        if reduced {
            self.rows.snap(1.0);
            self.scale.snap(1.0);
            self.opacity.set(1.0, FADE_IN, cx);
            return;
        }
        self.rows.set(1.0, appear.row, cx);
        if fixed {
            self.scale.snap(1.0);
        } else if self.opacity.value() <= 0.0 {
            self.scale.snap(appear.from_scale);
            self.opacity.snap(0.0);
            self.delay_until = Some(now + appear.delay);
        } else {
            // 关到一半重新打开:从当前值继续,不再等。
            self.opacity.set(1.0, appear.banner, cx);
            self.scale.set(1.0, appear.banner, cx);
        }
    }

    fn leave(&mut self, fixed: bool, dismiss: &BannerDismiss, reduced: bool, cx: &App) {
        self.delay_until = None;
        if reduced {
            self.opacity.set(0.0, FADE_OUT, cx);
            return;
        }
        if !fixed {
            let row = self.rows.step(cx);
            let floor = dismiss.shrink_to.min(0.99);
            self.leaving = Some(Leaving {
                row,
                floor: if row > floor { floor } else { 0.0 },
                opacity: self.opacity.step(cx),
                scale: self.scale.step(cx),
            });
        }
        self.rows.set(0.0, dismiss.row, cx);
    }
}

/// 图标、间距与负外边距,没有对应的 token。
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

impl Metrics {
    const fn of(size: ZxSize) -> Self {
        match size {
            ZxSize::Default => Self {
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
            ZxSize::Compact => Self {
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
}

macro_rules! svg {
    ($body:expr) => {
        concat!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">"##,
            $body,
            "</svg>"
        )
        .as_bytes()
    };
}

macro_rules! mark {
    ($d:literal) => {
        svg!(concat!(
            r##"<path fill="none" stroke="#000" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round" d=""##,
            $d,
            r##""/>"##
        ))
    };
}

const DISC: &[u8] = svg!(
    r##"<path fill="#000" d="M22.5 12a10.5 10.5 0 1 1-21 0 10.5 10.5 0 0 1 21 0z"/>"##
);
const TRIANGLE: &[u8] = svg!(
    r##"<path fill="#000" stroke="#000" stroke-width="1.5" stroke-linejoin="round" d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3Z"/>"##
);

/// 四种状态自带的实心图形:(形状的图集键与 SVG, 记号的图集键与 SVG)。
type StatusGlyph = ((&'static str, &'static [u8]), (&'static str, &'static [u8]));

fn status_glyph(status: BannerStatus) -> Option<StatusGlyph> {
    const DISC_KEY: (&str, &[u8]) = ("zx-banner/disc", DISC);
    Some(match status {
        BannerStatus::Default => return None,
        BannerStatus::Info => (
            DISC_KEY,
            ("zx-banner/info", mark!("M12 16.5v-5M12 7.5h.01")),
        ),
        BannerStatus::Success => (
            DISC_KEY,
            ("zx-banner/success", mark!("M8.5 12.25L11 14.75l4.5-5")),
        ),
        BannerStatus::Error => (
            DISC_KEY,
            ("zx-banner/error", mark!("M12 7.5v5M12 16.5h.01")),
        ),
        BannerStatus::Warning => (
            ("zx-banner/triangle", TRIANGLE),
            ("zx-banner/warning", mark!("M12 9.5V13M12 17h.01")),
        ),
    })
}

fn status_icon(status: BannerStatus, size: f32, cx: &App) -> AnyElement {
    let Some((shape, marks)) = status_glyph(status) else {
        return glyph(Glyph::Info)
            .size(px(size))
            .stroke_width(STROKE_WIDTH)
            .text_color(color(cx.zx().colors().foreground))
            .into_any_element();
    };
    let background = color(cx.zx().colors().background);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, cx| {
            let tone = window.text_style().color;
            for ((key, svg), ink) in [(shape, tone), (marks, background)] {
                // 只在图集分配失败时出错,这一帧不画即可。
                let _ = window.paint_svg(
                    bounds,
                    key.into(),
                    Some(svg),
                    TransformationMatrix::default(),
                    ink,
                    cx,
                );
            }
        },
    )
    .size(px(size))
    .into_any_element()
}

impl RenderOnce for Banner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            status,
            contrast,
            variant,
            size,
            icon,
            dismissible,
            dismiss_label,
            open,
            default_open,
            on_open_change,
            on_dismiss,
            motion,
            role,
            spacing,
            title,
            description,
            actions,
            announce,
            style,
        } = self;
        let size = resolve_size(size, cx);
        let fixed = variant == BannerVariant::Fixed;
        let state = window.use_keyed_state(part_id(&id, "zx-banner"), cx, |_, cx| BannerState {
            inner: default_open,
            last_open: None,
            rows: Tween::new(0.0, cx),
            opacity: Tween::new(0.0, cx),
            scale: Tween::new(1.0, cx),
            delay_until: None,
            leaving: None,
            height: 0.0,
            narrow: false,
            dismiss_hovered: false,
            root: cx.focus_handle(),
            dismiss: cx.focus_handle(),
        });
        let open = open.unwrap_or(state.read(cx).inner);
        let closing = state.read(cx).last_open == Some(true) && !open;
        let frame = state.update(cx, |state, cx| state.advance(open, fixed, &motion, cx));
        let (height, narrow, dismiss_hovered, root_focus, dismiss_focus) = {
            let state = state.read(cx);
            (
                state.height,
                state.narrow,
                state.dismiss_hovered && !window.last_input_was_touch(),
                state.root.clone(),
                state.dismiss.clone(),
            )
        };
        // 焦点不能留在正在消失的横幅里。
        if closing && root_focus.contains_focused(window, cx) {
            let root_focus = root_focus.clone();
            window.defer(cx, move |window, cx| {
                for _ in 0..FOCUS_STEPS {
                    window.focus_next(cx);
                    if !root_focus.contains_focused(window, cx) {
                        return;
                    }
                }
                window.blur(cx);
            });
        }
        if !frame.mounted {
            return div().hidden().into_any_element();
        }
        if frame.moving {
            window.request_animation_frame();
        }
        // 出现中的不抢点击,消失中的不会被点第二次。
        let interactive = open && frame.opacity > CLICKABLE;

        let metrics = Metrics::of(size);
        let described = description.is_some();
        let below = described || narrow;
        let palette = cx.zx().colors();
        let radii = cx.zx().radii();
        let (container, control) = (px(radii.container), px(radii.control));
        let foreground = color(palette.foreground);
        let muted = color(palette.muted_foreground);
        let background = color(palette.background);
        let hover = palette.hover;
        let tone_value = match status {
            BannerStatus::Default => palette.foreground,
            BannerStatus::Info => palette.info,
            BannerStatus::Success => palette.success,
            BannerStatus::Warning => palette.warning,
            BannerStatus::Error => palette.destructive,
        };
        let tone = color(tone_value);
        let fill = match contrast {
            BannerContrast::Low => color(hover),
            BannerContrast::High => color_alpha(
                tone_value,
                if status == BannerStatus::Default {
                    0.08
                } else {
                    0.12
                },
            ),
        };
        let role = role.unwrap_or(match status {
            BannerStatus::Warning | BannerStatus::Error => Role::Alert,
            _ => Role::Status,
        });

        // 缩放只作用在底色层,原点在上沿中点。
        let inset = (1.0 - frame.scale) / 2.0;
        let layer = div()
            .debug_selector(|| "zx-banner-fill".into())
            .absolute()
            .top_0()
            .left(relative(inset))
            .right(relative(inset))
            .bottom(relative(1.0 - frame.scale));
        let layer = if fixed {
            // 先铺不透明底色,下面滚动的内容不透出来。
            layer.bg(background).child(div().size_full().bg(fill))
        } else {
            layer.rounded(container).bg(fill)
        };

        let icon = match icon {
            None => status_icon(status, metrics.icon, cx),
            Some(ButtonIcon::Glyph(name)) => glyph(name)
                .size(px(metrics.icon))
                .stroke_width(STROKE_WIDTH)
                .into_any_element(),
            Some(ButtonIcon::Element(element)) => element,
        };
        let actions = actions.map(|actions| {
            render_actions(actions, below, interactive, foreground, size, window, cx)
        });
        let (inline_actions, below_actions) = if below {
            (None, actions)
        } else {
            (actions, None)
        };

        let dismiss = dismissible.then(|| {
            let ink = ease(
                part_id(&id, "zx-banner-dismiss-ink"),
                if dismiss_hovered { foreground } else { muted },
                Tier::Fast,
                window,
                cx,
            );
            let wash = ease(
                part_id(&id, "zx-banner-dismiss-bg"),
                color_alpha(hover, if dismiss_hovered { color(hover).a } else { 0.0 }),
                Tier::Fast,
                window,
                cx,
            );
            let selector = id.clone();
            BaseButton::new(part_id(&id, "dismiss"))
                .track_focus(&dismiss_focus)
                .debug_selector(move || format!("zx-banner-dismiss-{selector}"))
                .relative()
                .flex_none()
                .size(px(28.))
                .justify_center()
                .rounded(control)
                .my(px(metrics.pull))
                .ms(px(metrics.close_gap), cx)
                .me(px(-6.), cx)
                .bg(wash)
                .text_color(ink)
                .cursor_pointer()
                .accessibility_label(dismiss_label.unwrap_or_else(|| "Dismiss".into()))
                .on_hover({
                    let state = state.clone();
                    move |&hovered, _, cx| {
                        state.update(cx, |state, cx| {
                            state.dismiss_hovered = hovered;
                            cx.notify();
                        })
                    }
                })
                .when(interactive, |button| {
                    let state = state.clone();
                    button.on_click(move |_, window, cx| {
                        if let Some(on_dismiss) = &on_dismiss {
                            on_dismiss(window, cx);
                        }
                        state.update(cx, |state, cx| {
                            state.inner = false;
                            cx.notify();
                        });
                        if let Some(on_open_change) = &on_open_change {
                            on_open_change(false, window, cx);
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
                )
        });

        let text_column = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            // 标题、说明、下方操作区、✕ 按这个顺序画,Tab 顺序跟着走。
            .children(title.clone().map(|title| {
                div()
                    .debug_selector(|| "zx-banner-title".into())
                    .zx_text(TextRole::Subtitle, size)
                    .zx_weight(Weight::Semibold)
                    .child(title)
            }))
            .children(description.clone().map(|description| {
                div()
                    .debug_selector(|| "zx-banner-description".into())
                    .mt(px(2.))
                    .zx_text(TextRole::Subtitle, size)
                    .zx_weight(Weight::Normal)
                    .child(description)
            }))
            .children(
                below_actions.map(|actions| div().mt(px(metrics.below_gap)).child(actions)),
            );
        let row = div()
            .relative()
            .flex_row_dir(cx)
            .map(|row| {
                if below {
                    row.items_start()
                } else {
                    row.items_center()
                }
            })
            .child(
                div()
                    .debug_selector(|| "zx-banner-icon".into())
                    .flex()
                    .flex_none()
                    .items_center()
                    .w(px(metrics.icon))
                    .h(px(metrics.icon_box))
                    .me(px(metrics.icon_gap), cx)
                    .text_color(tone)
                    .child(icon),
            )
            .child(text_column)
            .children(inline_actions.map(|actions| {
                div()
                    .flex_none()
                    .my(px(metrics.pull))
                    .ms(px(metrics.actions_gap), cx)
                    .child(actions)
            }))
            .children(dismiss);

        // 量出高度(通栏滑动用)和内容框宽度(决定操作区位置),下一帧生效。
        let measure = canvas(
            {
                let state = state.clone();
                let pad = metrics.pad;
                move |bounds, window, cx| {
                    let height = f32::from(bounds.size.height);
                    let narrow = f32::from(bounds.size.width) - 2.0 * pad < NARROW;
                    let current = state.read(cx);
                    if current.height != height || current.narrow != narrow {
                        let state = state.clone();
                        window.defer(cx, move |_, cx| {
                            state.update(cx, |state, cx| {
                                state.height = height;
                                state.narrow = narrow;
                                cx.notify();
                            })
                        });
                    }
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();

        let selector = id.clone();
        let surface = div()
            .id(part_id(&id, "surface"))
            .debug_selector(move || format!("zx-banner-{selector}"))
            .role(role)
            .when_some(title, |surface, title| surface.aria_label(title))
            .when_some(description, |surface, description| {
                surface.aria_description(description)
            })
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .p(px(metrics.pad))
            .text_color(foreground)
            .child(layer)
            .child(row)
            .children(announce.map(|answer| {
                div()
                    .id(part_id(&id, "announce"))
                    .role(Role::Status)
                    .aria_label(answer)
                    .absolute()
                    .size(px(1.))
            }))
            .child(measure);

        let content = div()
            .w_full()
            .opacity(frame.opacity.clamp(0.0, 1.0))
            .pb(px(spacing))
            .child(if fixed && !cx.reduce_motion() {
                let offset = px((frame.rows - 1.0) * height);
                translate(surface, point(px(0.), offset)).into_any_element()
            } else {
                surface.into_any_element()
            });
        let height = if cx.reduce_motion() { 1.0 } else { frame.rows };
        let mut root = div()
            .w_full()
            .flex_none()
            .track_focus(&root_focus)
            // 点横幅本身不抢走别处的焦点。
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .child(MotionReveal::new(
                part_id(&id, "zx-banner-row"),
                height,
                content.into_any_element(),
            ));
        root.style().refine(&style);
        scoped(root).size(size).into_any_element()
    }
}

/// 同行时 ghost、secondary、primary(最强的贴末端),换到下方时反过来。
fn visual_rank(variant: ButtonVariant, below: bool) -> u8 {
    let rank = match variant {
        ButtonVariant::Primary => 2,
        ButtonVariant::Ghost => 0,
        _ => 1,
    };
    if below { 2 - rank } else { rank }
}

fn render_actions(
    actions: BannerActions,
    below: bool,
    interactive: bool,
    foreground: gpui_kit::Hsla,
    size: ZxSize,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let mut row = div().flex_row_dir(cx).flex_wrap().gap(px(8.));
    let container = div().debug_selector(|| "zx-banner-actions".into());
    if let Some(result) = actions.result {
        let progress = if result.appear {
            presence("zx-confirmation-result", true, Tier::Fast, window, cx).opacity()
        } else {
            1.0
        };
        let name = if result.approved {
            Glyph::Check
        } else {
            Glyph::Close
        };
        let row = row
            .child(
                div()
                    .debug_selector(|| "zx-confirmation-result".into())
                    .flex_row_dir(cx)
                    .items_center()
                    .gap(px(6.))
                    .h(px(28.))
                    .opacity(progress)
                    .zx_text(TextRole::Body, size)
                    .zx_weight(Weight::Normal)
                    .child(glyph(name).size(px(14.)).stroke_width(STROKE_WIDTH))
                    .child(result.text),
            );
        return container.child(row).into_any_element();
    }

    let mut style = Style::default();
    style.refine(row.style());
    let children = actions
        .actions
        .into_iter()
        .map(|action| {
            let rank = visual_rank(action.variant, below);
            let ghost = action.variant == ButtonVariant::Ghost;
            let on_click = action.on_click.filter(|_| interactive);
            let button = Button::new(action.id)
                .variant(action.variant)
                .size(ButtonSize::Compact)
                .text(action.text)
                .loading(action.loading)
                .disabled(action.disabled)
                .when(ghost, |button| button.text_color(foreground))
                .when_some(on_click, |button, on_click| {
                    button.on_click(move |event, window, cx| on_click(event, window, cx))
                });
            (rank, button.into_any_element())
        })
        .collect();
    container
        .child(Ranked { style, children })
        .into_any_element()
}

/// 按书写顺序绘制(Tab 顺序跟着绘制走)、按名次排位置的 flex 容器。
/// GPUI 的 tab group 会排到页面上所有组外元素之后,不能用它来调 Tab 顺序。
struct Ranked {
    style: Style,
    children: Vec<(u8, AnyElement)>,
}

impl Element for Ranked {
    type RequestLayoutState = ();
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
    ) -> (LayoutId, ()) {
        let mut ids: Vec<(u8, LayoutId)> = self
            .children
            .iter_mut()
            .map(|(rank, child)| (*rank, child.request_layout(window, cx)))
            .collect();
        ids.sort_by_key(|(rank, _)| *rank);
        let ids = ids.into_iter().map(|(_, id)| id);
        (window.request_layout(self.style.clone(), ids, cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for (_, child) in &mut self.children {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for (_, child) in &mut self.children {
            child.paint(window, cx);
        }
    }
}

/// 能用批准或拒绝回答的问题,回答原位替换按钮,高度不变。
///
/// ```ignore
/// Confirmation::new("build", "Run cargo build?")
///     .state(ConfirmationState::Requested)
///     .on_approve(|_, _| {})
/// ```
#[derive(IntoElement)]
pub struct Confirmation {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<ButtonIcon>,
    state: ConfirmationState,
    on_approve: Option<Handler>,
    on_deny: Option<Handler>,
    approve_label: SharedString,
    deny_label: SharedString,
    approved_label: SharedString,
    denied_label: SharedString,
    status: BannerStatus,
    contrast: BannerContrast,
    size: Option<ZxSize>,
    style: StyleRefinement,
}

impl Confirmation {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: None,
            state: ConfirmationState::default(),
            on_approve: None,
            on_deny: None,
            approve_label: "Approve".into(),
            deny_label: "Deny".into(),
            approved_label: "Approved".into(),
            denied_label: "Denied".into(),
            status: BannerStatus::default(),
            contrast: BannerContrast::default(),
            size: None,
            style: StyleRefinement::default(),
        }
    }

    /// 批准后会做什么。
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn state(mut self, state: ConfirmationState) -> Self {
        self.state = state;
        self
    }

    pub fn on_approve(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_approve = Some(Rc::new(handler));
        self
    }

    pub fn on_deny(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_deny = Some(Rc::new(handler));
        self
    }

    pub fn approve_label(mut self, label: impl Into<SharedString>) -> Self {
        self.approve_label = label.into();
        self
    }

    pub fn deny_label(mut self, label: impl Into<SharedString>) -> Self {
        self.deny_label = label.into();
        self
    }

    pub fn approved_label(mut self, label: impl Into<SharedString>) -> Self {
        self.approved_label = label.into();
        self
    }

    pub fn denied_label(mut self, label: impl Into<SharedString>) -> Self {
        self.denied_label = label.into();
        self
    }

    pub fn status(mut self, status: BannerStatus) -> Self {
        self.status = status;
        self
    }

    pub fn contrast(mut self, contrast: BannerContrast) -> Self {
        self.contrast = contrast;
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }
}

impl Styled for Confirmation {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Confirmation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let requested = self.state == ConfirmationState::Requested;
        let asked = window.use_keyed_state(part_id(&self.id, "zx-confirmation"), cx, |_, _| false);
        if requested && !*asked.read(cx) {
            asked.update(cx, |asked, _| *asked = true);
        }
        let mut actions = BannerActions::new();
        let mut answer = SharedString::default();
        if requested {
            let button = |name, variant, text, handler: Option<Handler>| {
                let action = BannerAction::new(part_id(&self.id, name))
                    .variant(variant)
                    .text(text);
                match handler {
                    Some(handler) => {
                        action.on_click(move |_, window, cx| handler(window, cx))
                    }
                    None => action,
                }
            };
            actions = actions
                .child(button(
                    "approve",
                    ButtonVariant::Primary,
                    self.approve_label.clone(),
                    self.on_approve.clone(),
                ))
                .child(button(
                    "deny",
                    ButtonVariant::Ghost,
                    self.deny_label.clone(),
                    self.on_deny.clone(),
                ));
        } else {
            let approved = self.state == ConfirmationState::Approved;
            answer = if approved {
                self.approved_label
            } else {
                self.denied_label
            };
            actions.result = Some(ConfirmationResult {
                approved,
                text: answer.clone(),
                appear: *asked.read(cx),
            });
        }

        let mut banner = Banner::new(self.id)
            .status(self.status)
            .contrast(self.contrast)
            .size(self.size)
            // 它是一个问题,不是要播报的状态。
            .role(Role::Group)
            .open(true)
            .child(BannerTitle::new(self.title))
            .child(actions);
        banner.icon = self.icon;
        banner.description = self.description;
        // 播报区从一开始就挂着,回答出现时写入文字。
        banner.announce = Some(answer);
        banner.style = self.style;
        banner
    }
}
