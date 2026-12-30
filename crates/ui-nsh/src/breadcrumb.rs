//! Breadcrumb。手感记录见 `components/breadcrumb/craft.md`。
//!
//! 整条一个高亮范围,链接、按钮与当前页按渲染顺序登记;末项与溢出都按量到的位置判断。

use std::collections::BTreeMap;
use std::rc::Rc;

use nsh_core::element::{JsHost, JsIn, JsOwned, JsValue, PropError, TsTypes, layout_rtl};
use nsh_core::open_url::check_url;
use nsh_core::platform::InputModality;
use nsh_core::prelude::*;
use nsh_core::{AccessibilityCurrent, PointerEvents, TransformKind, WebElement};

use crate::button::ButtonSlot;
use crate::glyphs::{Glyph, glyph, glyph_with};
use crate::menu::ContentFit;
use crate::primitives::{Group, Highlight, Tier, color_transition, group, highlight, leave};
use crate::theme::{Size, color, current_size, radius, reduced_motion, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::{TooltipSide, tooltip};
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 还没画过省略号时按它估宽。
const ELLIPSIS_WIDTH: f32 = 44.0;
/// 步骤菜单的最小宽度(8rem)。
const MENU_MIN: f32 = 128.0;
/// 禁用按钮的不透明度。
const DIM: f32 = 0.5;

struct Metrics {
    height: f32,
    pad: f32,
    /// 带分隔符的非末项收窄行尾:chevron 字形自带边距。
    tail: f32,
    gap: f32,
    max: f32,
    chevron: f32,
}

fn metrics() -> Metrics {
    match current_size() {
        Size::Default => Metrics {
            height: 28.0,
            pad: 8.0,
            tail: 6.0,
            gap: 6.0,
            max: 192.0,
            chevron: 14.0,
        },
        Size::Compact => Metrics {
            height: 24.0,
            pad: 6.0,
            tail: 4.0,
            gap: 4.0,
            max: 160.0,
            chevron: 12.0,
        },
    }
}

/// 除末项外每步后的分隔符。TSX:不传是 chevron,`null` 去掉,字符串替换字形。
#[derive(Debug, Clone, PartialEq, Default)]
pub enum BreadcrumbSeparator {
    #[default]
    Chevron,
    None,
    Text(SharedString),
}

impl From<&str> for BreadcrumbSeparator {
    fn from(text: &str) -> Self {
        BreadcrumbSeparator::Text(text.to_string().into())
    }
}

impl JsValue for BreadcrumbSeparator {
    fn ts_type(_types: &mut TsTypes) -> String {
        "string | null".into()
    }

    fn from_js(value: JsIn<'_>) -> Result<Self, PropError> {
        use nsh_core::element::JsKind;
        match value.kind() {
            JsKind::Undefined => Ok(BreadcrumbSeparator::Chevron),
            JsKind::Null => Ok(BreadcrumbSeparator::None),
            _ => SharedString::from_js(value).map(BreadcrumbSeparator::Text),
        }
    }

    fn to_js<'a>(&self, host: &'a dyn JsHost) -> Result<JsOwned<'a>, PropError> {
        match self {
            BreadcrumbSeparator::Text(text) => text.to_js(host),
            _ => Option::<SharedString>::None.to_js(host),
        }
    }
}

#[derive(Clone)]
struct Trail {
    group: Group,
    hover: Highlight,
    separator: Prop<BreadcrumbSeparator>,
    next: Stored<usize>,
    /// 当前排在最后的步骤。
    last: Memo<Option<usize>>,
    /// 导航自身的宽度,即一行能用的宽度。
    width: Signal<f32>,
    /// 启用溢出折叠时导航撑满父级,否则按内容定宽后量不到可用宽度。
    overflow: Signal<bool>,
}

/// The props of [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbProps {
    /// Accessible name of the navigation landmark.
    #[prop(default = SharedString::from("Breadcrumb"))]
    pub label: Prop<SharedString>,
    /// Pins the trail to 28px or 24px steps. Follows the surrounding setting when omitted.
    pub size: Prop<Option<Size>>,
    /// Glyph after every step but the last. A chevron by default; null removes it.
    #[prop(default)]
    pub separator: Prop<BreadcrumbSeparator>,
    /// A BreadcrumbList.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The path to the current page, with one hover highlight across every step.
#[component]
pub fn Breadcrumb(props: BreadcrumbProps) -> impl IntoElement {
    let _ = scope_size(move || props.size.get());
    let items = group();
    let hover = highlight(items.clone());
    let rects = items.rects;
    let last = computed(move || {
        let toward = if layout_rtl() { -1.0 } else { 1.0 };
        rects.with(|rects| {
            rects
                .iter()
                .max_by(|a, b| (a.1.x * toward).total_cmp(&(b.1.x * toward)))
                .map(|(&index, _)| index)
        })
    });
    let width = signal(0.0_f32);
    let overflow = signal(false);
    provide_context(Trail {
        group: items,
        hover: hover.clone(),
        separator: props.separator,
        next: stored(0),
        last,
        width,
        overflow,
    });
    provide_context(ContentFit(MENU_MIN));

    let area = hover
        .attach(view().flex_col().min_w(px(0.0)), |_| {})
        .child(
            hover
                .follower_view()
                .bg(color(|p| p.hover))
                .rounded(radius(|r| r.item)),
        )
        .child(props.children);
    typed(view(), TextRole::Body, Weight::NORMAL)
        .web_element(WebElement::Nav)
        .optional_label(move || Some(props.label.get()))
        .relative()
        .flex_col()
        .min_w(px(0.0))
        .max_w(Length::from(relative(1.0)))
        .style_when(move || overflow.get(), |s| s.w_full())
        .on_layout(move |frame: &Bounds<Points>| width.set(frame.size.width.0))
        .child(area)
}

#[derive(Debug, Clone, Copy, Default)]
struct Step {
    /// 在列表里的左缘与宽度。
    frame: Option<(f32, f32)>,
    ellipsis: bool,
    /// 当前页被截掉的宽度。
    cut: f32,
}

#[derive(Clone, Copy)]
struct Steps {
    all: Stored<BTreeMap<usize, Step>>,
    changed: Signal<u32>,
    next: Stored<usize>,
}

impl Steps {
    fn update(&self, id: usize, change: impl FnOnce(&mut Step)) {
        let changed = self.all.with(|all| {
            let step = all.entry(id).or_default();
            let before = (step.frame, step.ellipsis, step.cut);
            change(step);
            before != (step.frame, step.ellipsis, step.cut)
        });
        if changed {
            self.changed.update(|n| *n += 1);
        }
    }
}

/// 上次量到的每步宽度:藏起来的步骤用它,所以一放得下就回来。
#[derive(Default)]
struct Memory {
    count: Option<usize>,
    widths: Vec<f32>,
    ellipsis: Option<f32>,
    reported: Option<usize>,
}

/// 放得下需要藏几步:从第二步起藏,第一步、最后一个链接与当前页保留。
/// `shown` 按视觉顺序。
fn hidden_steps(memory: &mut Memory, shown: &[Step], total: usize, available: f32) -> usize {
    if memory.count != Some(total) {
        memory.widths = vec![0.0; total];
        memory.count = Some(total);
    }
    let at = shown.iter().position(|step| step.ellipsis);
    for (index, step) in shown.iter().enumerate() {
        let width = step.frame.map_or(0.0, |(_, width)| width);
        if Some(index) == at {
            memory.ellipsis = Some(width);
            continue;
        }
        // 省略号之后的项从末尾倒数出它是第几步。
        let slot = match at {
            Some(at) if index > at => total.checked_sub(shown.len() - index),
            _ => Some(index),
        };
        if let Some(slot) = slot.and_then(|slot| memory.widths.get_mut(slot)) {
            *slot = width + step.cut;
        }
    }
    let mut sum: f32 = memory.widths.iter().sum();
    let mut hidden = 0;
    if sum > available + 0.5 {
        sum += memory.ellipsis.unwrap_or(ELLIPSIS_WIDTH);
        let mut index = 1;
        while index + 3 <= total && sum > available + 0.5 {
            sum -= memory.widths[index];
            hidden += 1;
            index += 1;
        }
    }
    hidden
}

/// The props of [`BreadcrumbList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbListProps {
    /// Steps in the full path, current page included. Setting it turns on overflow collapsing.
    pub count: Prop<Option<u32>>,
    /// BreadcrumbItem parts.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`BreadcrumbList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbListEvent {
    /// How many steps to hide, starting from the second, so the path fits.
    #[args(hidden)]
    HiddenChange(u32),
}

/// The ordered steps of the trail, on one line.
#[component]
pub fn BreadcrumbList(props: BreadcrumbListProps, cx: Scope<BreadcrumbListEvent>) -> impl IntoElement {
    let trail = use_context::<Trail>().expect("BreadcrumbList 要放在 <Breadcrumb> 里");
    let steps = Steps {
        all: stored(BTreeMap::new()),
        changed: signal(0),
        next: stored(0),
    };
    provide_context(steps);
    let overflow = trail.overflow;
    effect(move || overflow.set(props.count.get().is_some()));

    let memory = stored(Memory::default());
    let (width, items) = (trail.width, trail.group.clone());
    let measure = move || {
        let report = |hidden: usize| {
            if memory.with(|m| m.reported.replace(hidden)) != Some(hidden) {
                cx.emit(BreadcrumbListEvent::HiddenChange(hidden as u32));
            }
        };
        let Some(total) = props.count.get_untracked() else {
            // 从没启用过就什么都不做。
            if memory.with(|m| m.count.take()).is_some() {
                report(0);
            }
            return;
        };
        let available = width.get_untracked();
        let mut shown: Vec<Step> = steps.all.with(|all| all.values().copied().collect());
        if available <= 0.0 || shown.iter().any(|step| step.frame.is_none()) {
            return;
        }
        let toward = if layout_rtl() { -1.0 } else { 1.0 };
        shown.sort_by(|a, b| {
            let x = |step: &Step| step.frame.map_or(0.0, |(x, _)| x * toward);
            x(a).total_cmp(&x(b))
        });
        let hidden = memory.with(|m| hidden_steps(m, &shown, total as usize, available));
        report(hidden);
    };
    let measure = Rc::new(measure);
    effect(move || {
        steps.changed.get();
        width.get();
        props.count.get();
        // 步骤挪了位置而自身尺寸没变时,高亮的矩形也要跟上
        items.measure();
        let measure = measure.clone();
        // 重跑时上一帧的回调随之取消,一轮布局里的上报合到一起算
        request_animation_frame(move |_| measure());
    });

    let items = trail.group;
    view()
        .web_element(WebElement::Ol)
        .flex_row()
        .items_center()
        .min_w(px(0.0))
        .on_layout(move |_: &Bounds<Points>| items.measure())
        .child(props.children)
}

#[derive(Clone, Copy)]
struct ItemContext {
    id: usize,
    steps: Steps,
    /// 当前页所在的项收缩,其他项保持宽度。
    page: Signal<bool>,
}

/// The props of [`BreadcrumbItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbItemProps {
    /// One step: a link, a button or the current page.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One step of the trail.
#[component]
pub fn BreadcrumbItem(props: BreadcrumbItemProps) -> impl IntoElement {
    let steps = use_context::<Steps>().expect("BreadcrumbItem 要放在 <BreadcrumbList> 里");
    let id = steps.next.with(|next| {
        *next += 1;
        *next
    });
    let page = signal(false);
    provide_context(ItemContext { id, steps, page });
    steps.update(id, |_| {});
    cleanup(move || {
        if steps.all.try_with(|all| all.remove(&id)).is_some()
            && let Some(changed) = steps.changed.try_get()
        {
            steps.changed.try_set(changed + 1);
        }
    });
    view()
        .web_element(WebElement::Li)
        .flex_row()
        .flex_shrink_0()
        .min_w(px(0.0))
        .style_when(move || page.get(), |s| s.flex_shrink(1.0))
        .on_layout(move |frame: &Bounds<Points>| {
            steps.update(id, |step| step.frame = Some((frame.origin.x.0, frame.size.width.0)));
        })
        .child(props.children)
}

/// 步骤里可截断的文字:画出的盒宽与不截断时的宽度。
#[derive(Clone, Copy)]
struct Label {
    parts: Stored<Vec<ElementRef>>,
    text: Signal<SharedString>,
    boxed: Signal<f32>,
    natural: Signal<f32>,
}

impl Label {
    fn new() -> Self {
        Label {
            parts: stored(Vec::new()),
            text: signal(SharedString::default()),
            boxed: signal(0.0),
            natural: signal(0.0),
        }
    }

    fn cut(&self) -> f32 {
        (self.natural.get() - self.boxed.get()).max(0.0)
    }

    fn part(self, child: Child) -> AnyElement {
        let node = element_ref();
        self.parts.with(|parts| parts.push(node));
        cleanup(move || {
            self.parts.try_with(|parts| parts.retain(|part| *part != node));
        });
        view()
            .element_ref(&node)
            .flex_row()
            .flex_shrink(1.0)
            .min_w(px(0.0))
            .overflow_hidden()
            .on_layout(move |frame: &Bounds<Points>| {
                self.boxed.set(frame.size.width.0);
                let parts = self.parts.with(|parts| parts.clone());
                spawn(async move {
                    let mut all = String::new();
                    for part in parts {
                        all.push_str(&part.text_content().await);
                    }
                    self.text.set(all.into());
                });
            })
            .child(
                text("")
                    .truncate()
                    .flex_shrink(1.0)
                    .min_w(px(0.0))
                    .child(child),
            )
            .into_element()
    }

    /// 看不见的不换行副本,只用来量全名的宽度。
    fn probe(self) -> impl IntoElement {
        text(move || self.text.get())
            .absolute()
            .left(px(0.0))
            .top(px(0.0))
            .whitespace_nowrap()
            .invisible()
            .accessibility_elements_hidden(true)
            .on_layout(move |frame: &Bounds<Points>| self.natural.set(frame.size.width.0))
    }
}

/// [`BreadcrumbEllipsis`] 告诉所在的按钮:内容只是省略号。
#[derive(Clone, Copy)]
struct Elided(Signal<bool>);

enum Kind {
    Link {
        href: Prop<Option<SharedString>>,
        as_child: Prop<bool>,
        auto_focus: Prop<bool>,
        click: Rc<dyn Fn()>,
    },
    Button {
        label: Prop<Option<SharedString>>,
        disabled: Prop<bool>,
        click: Rc<dyn Fn()>,
    },
    Page,
}

fn crumb(kind: Kind, children: Prop<Children>) -> AnyElement {
    let trail = use_context::<Trail>().expect("Breadcrumb 的部件要放在 <Breadcrumb> 里");
    let item = use_context::<ItemContext>();
    let index = trail.next.with(|next| {
        *next += 1;
        *next
    });
    let page = matches!(kind, Kind::Page);
    let as_child = matches!(&kind, Kind::Link { as_child, .. } if as_child.get_untracked());
    let disabled = match &kind {
        Kind::Button { disabled, .. } => *disabled,
        _ => Prop::from(false),
    };
    let elided = signal(false);
    let slot = match kind {
        Kind::Button { .. } => {
            let slot = ButtonSlot::inherit();
            provide_context(ButtonSlot::default());
            provide_context(Elided(elided));
            slot
        }
        _ => ButtonSlot::default(),
    };
    let entry = trail
        .group
        .item(index, move || disabled.get(), || false);

    let focused = signal(false);
    let expanded = slot.expanded.clone();
    let popup = slot.popup.is_some();
    let opened = {
        let expanded = expanded.clone();
        move || popup && expanded.as_ref().is_some_and(|open| open())
    };
    let hover = trail.hover.clone();
    let lit = computed({
        let opened = opened.clone();
        move || {
            !disabled.get() && (hover.active() == Some(index) || focused.get() || opened())
        }
    });
    let ended = {
        let last = trail.last;
        computed(move || page || last.get() == Some(index))
    };
    let separator = trail.separator;

    let label = Label::new();
    if page && let Some(item) = item {
        item.page.set(true);
        effect(move || {
            let cut = label.cut();
            item.steps.update(item.id, |step| step.cut = cut);
        });
    }

    let mut root = color_transition(view())
        .relative()
        .flex_row()
        .items_center()
        .min_w(px(0.0))
        .whitespace_nowrap()
        .gap(move || -> Length { px(metrics().gap).into() })
        .h(move || -> Length { px(metrics().height).into() })
        .pl(move || -> Length { px(metrics().pad).into() })
        .pr(move || -> Length {
            let metrics = metrics();
            let narrow = !ended.get() && separator.get() != BreadcrumbSeparator::None;
            px(if narrow { metrics.tail } else { metrics.pad }).into()
        })
        .rounded(radius(|r| r.item))
        .text_color(move || -> AdaptiveColor {
            if page || lit.get() {
                color(|p| p.foreground)()
            } else {
                color(|p| p.muted_foreground)()
            }
        })
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(0.0))
        });
    if !page {
        root = root.max_w(move || -> Length { px(metrics().max).into() });
    }

    // 指针进入或键盘聚焦那一刻才判断是否被截断
    let cut = signal(false);
    let read = move || cut.set(label.cut() > 0.5);
    let on_hover = slot.on_hover.clone();
    let left = slot.on_hover.clone();
    let on_focus = slot.on_focus.clone();
    let on_blur = slot.on_focus.clone();
    // 键盘聚焦时高亮跟过去,和指针悬停同一块底色
    let follow = trail.hover.clone();
    let focus = move |on: bool| {
        let keyboard = on && input_modality() == Some(InputModality::Keyboard);
        focused.set(keyboard);
        if keyboard {
            follow.set(Some(index));
        }
        if on {
            read();
        } else {
            let follow = follow.clone();
            request_animation_frame(move |_| follow.unfocus(index));
        }
    };
    if !as_child {
        let entered = focus.clone();
        root = root
            .on_mouse_enter(move |_: &MouseEvent| {
                read();
                on_hover.iter().for_each(|handler| handler(true));
            })
            .on_mouse_leave(move |_: &MouseEvent| left.iter().for_each(|handler| handler(false)))
            .on_focus(move |_: &()| {
                entered(true);
                on_focus.iter().for_each(|handler| handler(true));
            })
            .on_blur(move |_: &()| {
                focus(false);
                on_blur.iter().for_each(|handler| handler(false));
            });
    }

    root = match kind {
        Kind::Link {
            href,
            click,
            auto_focus,
            ..
        } if !as_child => {
            let mut root = root;
            if auto_focus.get_untracked() {
                let target = element_ref();
                root = root.element_ref(&target);
                // 挂载并布局后再取焦点
                request_animation_frame(move |_| target.focus());
            }
            root.role(AccessibilityRole::Link)
                .focusable(true)
                .cursor_pointer()
                .on_press(move |_: &PressEvent| {
                    cut.set(false);
                    click();
                    if let Some(href) = href.get_untracked()
                        && check_url(&href).is_ok()
                    {
                        drop(open_url(href.to_string()));
                    }
                })
        }
        Kind::Link { .. } => root,
        Kind::Button {
            label: name, click, ..
        } => {
            let mut root = root
                .role(AccessibilityRole::Button)
                .optional_label(move || {
                    name.get().or_else(|| {
                        elided
                            .get()
                            .then(|| SharedString::from("Show hidden steps"))
                    })
                })
                .disabled(disabled)
                .focusable(move || !disabled.get())
                .cursor_pointer()
                .accessibility_state(move || AccessibilityState {
                    expanded: expanded.as_ref().map(|open| open()),
                    has_popup: popup,
                    ..AccessibilityState::default()
                })
                .style_when(
                    move || disabled.get(),
                    |s| s.opacity(DIM).pointer_events(PointerEvents::None),
                )
                .on_press(move |_: &PressEvent| {
                    cut.set(false);
                    click();
                });
            if let Some(anchor) = slot.anchor {
                root = root.element_ref(&anchor);
            }
            for handler in slot.on_press {
                root = root.on_press(move |_: &PressEvent| handler());
            }
            for handler in slot.on_press_down {
                root = root.on_press_down(move |_: &PressEvent| handler());
            }
            for handler in slot.on_key_down {
                root = root.on_key_down(move |event: &KeyEvent| handler(event));
            }
            if let Some(description) = slot.description {
                root = root.accessibility_description(move || description());
            }
            root
        }
        Kind::Page => root
            .role(AccessibilityRole::Link)
            .disabled(true)
            .accessibility_state(|| AccessibilityState {
                current: Some(AccessibilityCurrent::Page),
                ..AccessibilityState::default()
            }),
    };

    let content = if as_child {
        root.child(children)
    } else {
        root.children_each(children, move |child, _| {
            if child.is_text() {
                label.part(child)
            } else {
                view().flex_shrink_0().child(child).into_element()
            }
        })
    };
    let content = content
        .child(separator_view(separator, ended, popup, lit))
        .child(label.probe());

    let crumb = entry
        .attach(view().flex_row().flex_shrink(1.0).min_w(px(0.0)))
        .child(content.flex_shrink(1.0));
    tooltip()
        .content(move || label.text.get())
        .side(TooltipSide::Bottom)
        // 放得下、或自己的菜单开着时不弹
        .open(move || (!cut.get() || opened()).then_some(false))
        .child(crumb)
        .flex_row()
        .flex_shrink(1.0)
        .min_w(px(0.0))
        .into_element()
}

/// 分隔符在步骤里面,高亮盖住它,步骤之间没有死区。开菜单的步骤点亮时 chevron 转向下。
fn separator_view(
    separator: Prop<BreadcrumbSeparator>,
    ended: Memo<bool>,
    popup: bool,
    lit: Memo<bool>,
) -> impl IntoElement {
    dynamic(move || {
        if ended.get() {
            return Vec::new();
        }
        let shown = match separator.get() {
            BreadcrumbSeparator::None => return Vec::new(),
            BreadcrumbSeparator::Text(shown) => text(shown).into_element(),
            BreadcrumbSeparator::Chevron => {
                let rtl = layout_rtl();
                let turned = move || match (popup && lit.get(), rtl) {
                    (false, _) => 0.0,
                    (true, false) => 90.0,
                    (true, true) => -90.0,
                };
                let angle = animated_value(untracked(turned));
                effect(move || {
                    let to = turned();
                    untracked(|| {
                        if reduced_motion() {
                            angle.set(to);
                        } else {
                            leave(&angle, to, Tier::Slow);
                        }
                    });
                });
                let side = metrics().chevron;
                let icon = view().child(glyph_with(Glyph::ChevronRight, Some(side), None));
                view()
                    .bind_transform(TransformKind::Rotate, &angle)
                    .child(if rtl { icon.scale_x(-1.0) } else { icon })
                    .into_element()
            }
        };
        vec![
            view()
                .flex_row()
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .text_color(color(|p| p.muted_foreground))
                .child(shown)
                .into_element(),
        ]
    })
}

/// The props of [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbLinkProps {
    /// Where the step goes.
    pub href: Prop<Option<SharedString>>,
    /// Uses the single child element, such as a router link, as the step.
    #[prop(default)]
    pub as_child: Prop<bool>,
    /// Takes focus when it mounts.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Label, optionally with a leading icon. Long text is cut and shown in full in a tooltip.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`BreadcrumbLink`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbLinkEvent {
    /// The link is followed.
    Click,
}

/// A step that goes somewhere.
#[component]
pub fn BreadcrumbLink(props: BreadcrumbLinkProps, cx: Scope<BreadcrumbLinkEvent>) -> impl IntoElement {
    crumb(
        Kind::Link {
            href: props.href,
            as_child: props.as_child,
            auto_focus: props.auto_focus,
            click: Rc::new(move || cx.emit(BreadcrumbLinkEvent::Click)),
        },
        props.children,
    )
}

/// The props of [`BreadcrumbButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbButtonProps {
    /// Accessible name, needed when the content is only the ellipsis.
    pub label: Prop<Option<SharedString>>,
    /// Dimmed and not clickable.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Label or ellipsis. Can serve as a dropdown trigger.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The events of a [`BreadcrumbButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BreadcrumbButtonEvent {
    /// The step is pressed.
    Click,
}

/// A step that opens a menu or expands the trail in place.
#[component]
pub fn BreadcrumbButton(
    props: BreadcrumbButtonProps,
    cx: Scope<BreadcrumbButtonEvent>,
) -> impl IntoElement {
    crumb(
        Kind::Button {
            label: props.label,
            disabled: props.disabled,
            click: Rc::new(move || cx.emit(BreadcrumbButtonEvent::Click)),
        },
        props.children,
    )
}

/// The props of [`BreadcrumbPage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BreadcrumbPageProps {
    /// Name of the current page. It is the one step that shrinks when space runs out.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The current page, the last step.
#[component]
pub fn BreadcrumbPage(props: BreadcrumbPageProps) -> impl IntoElement {
    crumb(Kind::Page, props.children)
}

/// The collapsed middle of the trail, drawn as three dots.
#[component]
pub fn BreadcrumbEllipsis() -> impl IntoElement {
    if let Some(item) = use_context::<ItemContext>() {
        item.steps.update(item.id, |step| step.ellipsis = true);
        cleanup(move || {
            item.steps.all.try_with(|all| {
                if let Some(step) = all.get_mut(&item.id) {
                    step.ellipsis = false;
                }
            });
        });
    }
    let button = use_context::<Elided>();
    if let Some(Elided(elided)) = button {
        elided.set(true);
    }
    let root = view().flex_row().child(glyph(Glyph::Dots));
    match button {
        Some(_) => root,
        None => root.optional_label(|| Some("More".into())),
    }
}
