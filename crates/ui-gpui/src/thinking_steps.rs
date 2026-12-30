//! `ThinkingSteps`:可折叠的执行过程——推理、工具调用、来源和计划,步骤逐条出现。
//! 手感记录见 `components/thinking-steps/craft.md`。
//!
//! ```ignore
//! ThinkingSteps::new("research")
//!     .child(ThinkingStepsHeader::new())
//!     .child(ThinkingStepsContent::new().child(ThinkingStep::new("done", "Done").last(true)))
//! ```

use std::f32::consts::FRAC_PI_2;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::animation::{Lerp as _, cubic_bezier};
use gpui_kit::base::{Button as BaseButton, TestSupportExt as _};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ElementId, FocusHandle, ImageSource, LineCap, LineJoin, ObjectFit,
    PathBuilder, PathStyle, Pixels, Role, SharedString, StrokeOptions, Window, canvas, div, img,
    point, px,
};

use crate::badge::{Badge, BadgeColor};
use crate::button::ButtonIcon;
use crate::glyphs::glyph;
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, timed};
use crate::region::region;
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, focus_ring, resolve_size, scoped};
use crate::thinking_indicator::shimmer;
use crate::tokens::Timing;

/// 根宽度。
const WIDTH: f32 = 320.0;
/// 步骤内容淡入时长。
const ENTER: Duration = Duration::from_millis(240);
/// 步骤内容默认延后。
const DELAY: Duration = Duration::from_millis(80);

type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App)>;
type Toggle = Rc<dyn Fn(&mut Window, &mut App)>;

fn child_key(id: &ElementId, name: &'static str) -> ElementId {
    ElementId::NamedChild(id.clone().into(), name.into())
}

/// 从 `delay` 起按 `duration` 缓出到 1 的进度;没到 1 时请求下一帧。
fn fade_in(
    id: ElementId,
    delay: Duration,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> f32 {
    let created = window.use_keyed_state(id, cx, |_, cx| cx.background_executor().now());
    let elapsed = cx
        .background_executor()
        .now()
        .saturating_duration_since(*created.read(cx));
    let progress =
        (elapsed.saturating_sub(delay).as_secs_f32() / duration.as_secs_f32()).clamp(0.0, 1.0);
    if progress < 1.0 {
        window.request_animation_frame();
    }
    cubic_bezier(0.0, 0.0, 0.58, 1.0)(progress)
}

/// 右箭头,`turn` 为 0 时指向右、为 1 时指向下。
fn chevron(turn: f32, stroke: f32, side: f32) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds: Bounds<Pixels>, _, window, _| {
            let scale = f32::from(bounds.size.width) / 24.0;
            let (sin, cos) = (turn * FRAC_PI_2).sin_cos();
            let at = |x: f32, y: f32| {
                let (x, y) = (x - 12.0, y - 12.0);
                bounds.center() + point(px((x * cos - y * sin) * scale), px((x * sin + y * cos) * scale))
            };
            let mut path = PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
                line_width: stroke * scale,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..StrokeOptions::default()
            }));
            path.move_to(at(9.0, 6.0));
            path.line_to(at(15.0, 12.0));
            path.line_to(at(9.0, 18.0));
            let color = window.text_style().color;
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(side))
    .flex_none()
}

/// 标题行与二级标题行。
struct Trigger {
    id: ElementId,
    open: bool,
    text: SharedString,
    meta: Option<SharedString>,
    shimmer: bool,
    /// 二级标题:内边距与间距更小。
    nested: bool,
    toggle: Toggle,
}

#[derive(Default)]
struct TriggerState {
    hovered: bool,
    focus: Option<FocusHandle>,
}

impl Trigger {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<> {
        let Self {
            id,
            open,
            text,
            meta,
            shimmer: shimmering,
            nested,
            toggle,
        } = self;
        let state = window.use_keyed_state(child_key(&id, "state"), cx, |_, _| {
            TriggerState::default()
        });
        let focus = state.update(cx, |state, cx| {
            state
                .focus
                .get_or_insert_with(|| cx.focus_handle().tab_stop(true))
                .clone()
        });
        let hovered = state.read(cx).hovered && !window.last_input_was_touch();
        let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
        let lit = open || hovered;
        let hover = timed(
            child_key(&id, "hover"),
            if hovered { 1.0 } else { 0.0 },
            Timing::COLOR,
            window,
            cx,
        );
        let light = timed(
            child_key(&id, "light"),
            if lit { 1.0 } else { 0.0 },
            Timing::COLOR,
            window,
            cx,
        );
        let turn = timed(
            child_key(&id, "turn"),
            if open { 1.0 } else { 0.0 },
            Timing {
                duration: Tier::Fast.token().duration,
                ..Timing::COLOR
            },
            window,
            cx,
        );
        let turn = if cx.reduce_motion() {
            if open { 1.0 } else { 0.0 }
        } else {
            turn
        };

        let zx = resolve_size(None, cx);
        let colors = cx.zx().colors();
        let muted = color(colors.muted_foreground);
        let foreground = muted.lerp(&color(colors.foreground), light);
        let fill = color(colors.hover).opacity(hover);
        let radius = cx.zx().radii().item;
        let (pad_x, pad_y, chevron_size) = match zx {
            ZxSize::Default => (12.0, 8.0, 16.0),
            ZxSize::Compact => (10.0, 6.0, 14.0),
        };
        let (pad_y, gap) = if nested { (4.0, 6.0) } else { (pad_y, 10.0) };
        let weight = if open { Weight::Semibold } else { Weight::Normal };
        let title = if shimmering {
            shimmer(child_key(&id, "shimmer"), text.clone()).into_any_element()
        } else {
            text.clone().into_any_element()
        };
        let name = match &meta {
            Some(meta) => SharedString::from(format!("{text} {meta}")),
            None => text.clone(),
        };
        let hover_state = state.clone();

        let selector = id.to_string();
        BaseButton::new(id)
            .track_focus(&focus)
            .accessibility_label(name)
            .aria_expanded(open)
            .debug_selector(move || format!("zx-trigger-{selector}"))
            .relative()
            .flex()
            .items_center()
            .gap(px(gap))
            .px(px(pad_x))
            .py(px(pad_y))
            .max_w_full()
            .rounded(px(radius))
            .bg(fill)
            .cursor_pointer()
            .text_color(foreground)
            .on_hover(move |over, _, cx| {
                hover_state.update(cx, |state, cx| {
                    state.hovered = *over;
                    cx.notify();
                })
            })
            .on_click(move |_, window, cx| toggle(window, cx))
            .child(
                div()
                    .relative()
                    .min_w_0()
                    .zx_weight(weight)
                    // 按 semibold 占宽,加粗不推动箭头。
                    .child(div().invisible().zx_weight(Weight::Semibold).child(text))
                    .child(div().absolute().left_0().top_0().whitespace_nowrap().child(title)),
            )
            .children(meta.map(|meta| div().flex_none().text_color(muted).child(meta)))
            .child(chevron(turn, 1.5 + 0.5 * light, chevron_size))
            .children(ringed.then(|| focus_ring(cx).absolute().inset_0().rounded(px(radius))))
    }
}

/// 根。`id` 在同一层级里唯一。
#[derive(IntoElement)]
pub struct ThinkingSteps {
    id: ElementId,
    open: Option<bool>,
    default_open: bool,
    running: Option<bool>,
    size: Option<ZxSize>,
    on_open_change: Option<OpenHandler>,
    parts: Vec<ThinkingStepsPart>,
}

/// 根的直接子部件。
pub enum ThinkingStepsPart {
    Header(ThinkingStepsHeader),
    Content(ThinkingStepsContent),
}

impl From<ThinkingStepsHeader> for ThinkingStepsPart {
    fn from(part: ThinkingStepsHeader) -> Self {
        Self::Header(part)
    }
}

impl From<ThinkingStepsContent> for ThinkingStepsPart {
    fn from(part: ThinkingStepsContent) -> Self {
        Self::Content(part)
    }
}

impl ThinkingSteps {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: None,
            default_open: true,
            running: None,
            size: None,
            on_open_change: None,
            parts: Vec::new(),
        }
    }

    /// 受控的开合。
    pub fn open(mut self, open: impl Into<Option<bool>>) -> Self {
        self.open = open.into();
        self
    }

    /// 默认 `true`。
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// 进行中:展开且标题扫光,结束后自动收起;读者手动开合过就以他为准。
    pub fn running(mut self, running: impl Into<Option<bool>>) -> Self {
        self.running = running.into();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    pub fn child(mut self, part: impl Into<ThinkingStepsPart>) -> Self {
        self.parts.push(part.into());
        self
    }
}

impl RenderOnce for ThinkingSteps {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            default_open,
            running,
            size,
            on_open_change,
            parts,
        } = self;
        // 读者最后一次手动开合。
        let manual = window.use_keyed_state(child_key(&id, "manual"), cx, |_, _| None::<bool>);
        let shown = open
            .or(*manual.read(cx))
            .or(running)
            .unwrap_or(default_open);
        let toggle: Toggle = Rc::new(move |window, cx| {
            manual.update(cx, |manual, cx| {
                *manual = Some(!shown);
                cx.notify();
            });
            if let Some(handler) = &on_open_change {
                handler(!shown, window, cx);
            }
        });
        let zx = resolve_size(size, cx);
        let colors = cx.zx().colors();
        let foreground = color(colors.foreground);
        let muted = color(colors.muted_foreground);
        let running = running.unwrap_or(false);

        let mut root = div()
            .id(id)
            .test_support()
            .flex()
            .flex_col()
            .items_start()
            .w(px(WIDTH))
            .max_w_full()
            .zx_text(TextRole::Body, zx)
            .zx_weight(Weight::Normal)
            .text_color(foreground);
        for part in parts {
            root = root.child(match part {
                ThinkingStepsPart::Header(header) => {
                    let toggle = toggle.clone();
                    scoped(Lazy::new(move |window, cx| {
                        Trigger {
                            id: "zx-thinking-header".into(),
                            open: shown,
                            text: header.text,
                            meta: header.meta,
                            shimmer: running,
                            nested: false,
                            toggle,
                        }
                        .render(window, cx)
                        .into_any_element()
                    }))
                    .size(zx)
                    .into_any_element()
                }
                ThinkingStepsPart::Content(content) => {
                    let (pad_x, top, bottom) = (12.0, 4.0, 12.0);
                    scoped(
                        region(
                            "zx-thinking-panel",
                            shown,
                            div()
                                .debug_selector(|| "zx-thinking-panel".into())
                                .flex()
                                .flex_col()
                                .w_full()
                                .px(px(pad_x))
                                .pt(px(top))
                                .pb(px(bottom))
                                .text_color(muted)
                                .children(content.children),
                        )
                        .follow(),
                    )
                    .size(zx)
                    .into_any_element()
                }
            });
        }
        root
    }
}

/// 在布局阶段才构建的子树,让它读到区域设置。
#[derive(IntoElement)]
struct Lazy(Box<dyn FnOnce(&mut Window, &mut App) -> AnyElement>);

impl Lazy {
    fn new(build: impl FnOnce(&mut Window, &mut App) -> AnyElement + 'static) -> Self {
        Self(Box::new(build))
    }
}

impl RenderOnce for Lazy {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        (self.0)(window, cx)
    }
}

/// 标题行,点击开合。默认文字 `Thinking`。
pub struct ThinkingStepsHeader {
    text: SharedString,
    meta: Option<SharedString>,
}

impl ThinkingStepsHeader {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Self {
            text: "Thinking".into(),
            meta: None,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    /// 标签后的时长、计数。
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }
}

/// 面板。直接放文字即推理过程,放步骤则纵向排列。
#[derive(Default)]
pub struct ThinkingStepsContent {
    children: Vec<AnyElement>,
}

impl ThinkingStepsContent {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for ThinkingStepsContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// 步骤状态。`Pending` 完全不渲染,改成别的值就是流式追加一步。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThinkingStepStatus {
    #[default]
    Complete,
    Active,
    Pending,
    Upcoming,
    Error,
}

/// 地址常来自模型:只放行 http(s) 与站内路径,其余当纯文本。
pub fn thinking_step_href(href: &str) -> Option<&str> {
    let scheme = |scheme: &str| {
        href.get(..scheme.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    };
    let web = scheme("http://") || scheme("https://");
    let path = href
        .strip_prefix('/')
        .is_some_and(|rest| !rest.starts_with(['/', '\\']));
    (web || path).then_some(href).filter(|href| !href.contains(['\t', '\n', '\r']))
}

/// 一个步骤。`id` 在同一个面板里唯一。
#[derive(IntoElement)]
pub struct ThinkingStep {
    id: ElementId,
    label: SharedString,
    meta: Option<SharedString>,
    description: Option<SharedString>,
    href: Option<SharedString>,
    status: ThinkingStepStatus,
    icon: Option<ButtonIcon>,
    show_icon: bool,
    delay: Duration,
    last: bool,
    children: Vec<AnyElement>,
}

impl ThinkingStep {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            meta: None,
            description: None,
            href: None,
            status: ThinkingStepStatus::default(),
            icon: None,
            show_icon: true,
            delay: DELAY,
            last: false,
            children: Vec::new(),
        }
    }

    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    pub fn status(mut self, status: ThinkingStepStatus) -> Self {
        self.status = status;
        self
    }

    pub fn icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// 关掉时图标位画一个圆点。
    pub fn show_icon(mut self, show: bool) -> Self {
        self.show_icon = show;
        self
    }

    /// 内容淡入前的延迟,默认 80ms。
    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }

    /// 最后一步不画连接线。
    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }
}

impl ParentElement for ThinkingStep {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ThinkingStep {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        use ThinkingStepStatus as Status;
        if self.status == Status::Pending {
            return div().into_any_element();
        }
        let Self {
            id,
            label,
            meta,
            description,
            href,
            status,
            icon,
            show_icon,
            delay,
            last,
            children,
        } = self;
        let opacity = fade_in(child_key(&id, "fade"), delay, ENTER, window, cx);
        let zx = resolve_size(None, cx);
        let colors = cx.zx().colors();
        let muted = color(colors.muted_foreground);
        let foreground = color(colors.foreground);
        let destructive = color(colors.destructive);
        let line_color = color(colors.border).opacity(0.6);
        let focus_radius = 4.0;
        let (tone, weight) = match status {
            Status::Upcoming => (muted, Weight::Normal),
            Status::Error => (destructive, Weight::Semibold),
            _ => (foreground, Weight::Semibold),
        };
        let icon_color = match status {
            Status::Error => destructive,
            Status::Upcoming => muted.opacity(0.6),
            _ => muted,
        };
        let icon_size = match zx {
            ZxSize::Default => 14.0,
            ZxSize::Compact => 12.0,
        };
        let selector = id.to_string();
        let named = move |part: &str| format!("zx-step-{selector}-{part}");
        let icon = match icon.filter(|_| show_icon) {
            Some(ButtonIcon::Glyph(name)) => glyph(name)
                .stroke_width(1.5)
                .size(px(icon_size))
                .into_any_element(),
            Some(ButtonIcon::Element(element)) => element,
            None => div()
                .size(px(6.))
                .rounded_full()
                .bg(muted.opacity(0.6))
                .into_any_element(),
        };
        let rail = div()
            .flex_none()
            .w(px(14.))
            .flex()
            .flex_col()
            .items_center()
            .pt(px(2.))
            .child(
                div()
                    .size(px(14.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(icon_color)
                    .child(icon),
            )
            .when(!last, |rail| {
                let name = named("connector");
                rail.child(
                    div()
                        .debug_selector(move || name)
                        .flex_1()
                        .w(px(1.))
                        .mt(px(4.))
                        .bg(line_color),
                )
            });

        let shown: SharedString = if status == Status::Active {
            format!("{label}…").into()
        } else {
            label.clone()
        };
        let text = if status == Status::Active {
            shimmer(child_key(&id, "shimmer"), shown.clone()).into_any_element()
        } else {
            shown.clone().into_any_element()
        };
        let link = href
            .as_ref()
            .and_then(|href| thinking_step_href(href))
            .map(|href| SharedString::from(href.to_owned()));
        let label = match link {
            None => div().min_w_0().child(text).into_any_element(),
            Some(href) => {
                let focus = window
                    .use_keyed_state(child_key(&id, "focus"), cx, |_, cx| {
                        cx.focus_handle().tab_stop(true)
                    })
                    .read(cx)
                    .clone();
                let ringed = focus.is_focused(window) && window.last_input_was_keyboard();
                let name = named("link");
                BaseButton::new(child_key(&id, "link"))
                    .track_focus(&focus)
                    .role(Role::Link)
                    .accessibility_label(format!("{shown} (opens in a new tab)"))
                    .debug_selector(move || name)
                    .relative()
                    .min_w_0()
                    // 底层 Button 把行高设成 1 倍,链接行会比其他步骤矮。
                    .zx_text(TextRole::Body, zx)
                    .cursor_pointer()
                    .hover(|link| link.underline())
                    .on_click(move |_, _, cx| cx.open_url(&href))
                    .child(text)
                    .children(
                        ringed.then(|| focus_ring(cx).absolute().inset_0().rounded(px(focus_radius))),
                    )
                    .into_any_element()
            }
        };
        let label_name = named("label");
        let column = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .flex()
                    .items_baseline()
                    .gap(px(8.))
                    .child(
                        div()
                            .debug_selector(move || label_name)
                            .flex()
                            .min_w_0()
                            .zx_weight(weight)
                            .text_color(tone)
                            .child(label),
                    )
                    .children(meta.map(|meta| div().flex_none().text_color(muted).child(meta))),
            )
            .children(description.map(|text| div().text_color(muted).child(text)))
            .children(children);
        let row_name = named("row");
        let body = div()
            .debug_selector(move || row_name)
            .flex()
            .w_full()
            .gap(px(10.))
            .px(px(8.))
            .py(px(6.))
            .opacity(opacity)
            .child(rail)
            .child(column);
        region(id, true, body)
            .appear()
            .tier(Tier::Slow)
            .into_any_element()
    }
}

/// 步骤内的二级折叠,默认收起,状态独立于根。
#[derive(IntoElement)]
pub struct ThinkingStepDetails {
    id: ElementId,
    summary: SharedString,
    details: Vec<SharedString>,
    children: Vec<AnyElement>,
}

impl ThinkingStepDetails {
    pub fn new(id: impl Into<ElementId>, summary: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            summary: summary.into(),
            details: Vec::new(),
            children: Vec::new(),
        }
    }

    /// 每项一行。
    pub fn details(mut self, lines: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.details = lines.into_iter().map(Into::into).collect();
        self
    }
}

impl ParentElement for ThinkingStepDetails {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ThinkingStepDetails {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            summary,
            details,
            children,
        } = self;
        let open = window.use_keyed_state(child_key(&id, "open"), cx, |_, _| false);
        let shown = *open.read(cx);
        let zx = resolve_size(None, cx);
        let muted = color(cx.zx().colors().muted_foreground);
        let pad = match zx {
            ZxSize::Default => 12.0,
            ZxSize::Compact => 10.0,
        };
        let trigger = Trigger {
            id: id.clone(),
            open: shown,
            text: summary,
            meta: None,
            shimmer: false,
            nested: true,
            toggle: Rc::new(move |_, cx| {
                open.update(cx, |open, cx| {
                    *open = !*open;
                    cx.notify();
                })
            }),
        }
        .render(window, cx);
        div()
            .flex()
            .flex_col()
            .items_start()
            .mt(px(4.))
            // 让按钮文字与步骤标签对齐。
            .ml(px(-pad))
            .child(trigger)
            .child(
                region(
                    child_key(&id, "panel"),
                    shown,
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .pt(px(2.))
                        .pl(px(pad))
                        .zx_text(TextRole::Caption, zx)
                        .text_color(muted)
                        .children(details)
                        .children(children),
                )
                .follow(),
            )
    }
}

/// 一排来源徽章,可换行。
#[derive(IntoElement, Default)]
pub struct ThinkingStepSources {
    children: Vec<AnyElement>,
}

impl ThinkingStepSources {
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for ThinkingStepSources {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ThinkingStepSources {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_wrap()
            .gap(px(6.))
            .mt(px(4.))
            .children(self.children)
    }
}

/// 一枚来源徽章。
#[derive(IntoElement)]
pub struct ThinkingStepSource {
    id: ElementId,
    text: SharedString,
    color: BadgeColor,
    delay: Duration,
}

impl ThinkingStepSource {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            color: BadgeColor::Gray,
            delay: Duration::ZERO,
        }
    }

    pub fn color(mut self, color: BadgeColor) -> Self {
        self.color = color;
        self
    }

    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

impl RenderOnce for ThinkingStepSource {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opacity = fade_in(
            child_key(&self.id, "fade"),
            self.delay,
            Tier::Moderate.token().duration,
            window,
            cx,
        );
        div()
            .opacity(opacity)
            .child(Badge::new(self.text).size(ZxSize::Compact).color(self.color))
    }
}

/// 步骤里的图片与说明。
#[derive(IntoElement)]
pub struct ThinkingStepImage {
    id: ElementId,
    source: ImageSource,
    alt: SharedString,
    caption: Option<SharedString>,
    delay: Duration,
}

impl ThinkingStepImage {
    pub fn new(id: impl Into<ElementId>, source: impl Into<ImageSource>) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            alt: SharedString::default(),
            caption: None,
            delay: Duration::ZERO,
        }
    }

    pub fn alt(mut self, alt: impl Into<SharedString>) -> Self {
        self.alt = alt.into();
        self
    }

    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn delay(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

impl RenderOnce for ThinkingStepImage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let opacity = fade_in(
            child_key(&self.id, "fade"),
            self.delay,
            Tier::Moderate.token().duration,
            window,
            cx,
        );
        let zx = resolve_size(None, cx);
        let muted = color(cx.zx().colors().muted_foreground);
        let radius = cx.zx().radii().container;
        let edge = color_alpha(if cx.zx().is_dark() { 0xFFFFFFFF } else { 0x000000FF }, 0.1);
        div()
            .id(self.id)
            .test_support()
            .flex()
            .flex_col()
            .gap(px(4.))
            .mt(px(6.))
            .opacity(opacity)
            .child(
                div()
                    .id("zx-step-image")
                    .role(Role::Image)
                    .aria_label(self.alt)
                    .relative()
                    .w_full()
                    .max_w(px(200.))
                    .child(
                        img(self.source)
                            .w_full()
                            .object_fit(ObjectFit::Cover)
                            .rounded(px(radius)),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .border_1()
                            .border_color(edge)
                            .rounded(px(radius)),
                    ),
            )
            .children(self.caption.map(|caption| {
                div()
                    .zx_text(TextRole::Caption, zx)
                    .text_color(muted)
                    .child(caption)
            }))
    }
}
