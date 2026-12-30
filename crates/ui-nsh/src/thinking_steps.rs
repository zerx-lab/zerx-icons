//! ThinkingSteps:可折叠的思考过程与步骤列表。行为见 `components/thinking-steps/craft.md`。

use std::rc::Rc;

use nsh_core::TransformKind;
use nsh_core::element::{
    Animation, Child, ImageSrc, Slot, layout_rtl, open_url, request_animation_frame,
};
use nsh_core::prelude::*;

use crate::badge::{BadgeColor, badge};
use crate::field::faded;
use crate::glyphs::{Glyph, glyph, icon_size_scope, stroke_scope};
use crate::primitives::{Tier, collapse_kept, color_transition, fade, shimmer, travel};
use crate::theme::{Size, color, is_dark, palette, radius, reduced_motion, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::typography::{TextRole, typed};

#[cfg(test)]
mod tests;

/// 步骤状态。`Pending` 完全不渲染,改成其他值就是流式追加一步。
#[derive(Debug, Clone, Copy, PartialEq, Default, PropEnum)]
pub enum ThinkingStepStatus {
    #[default]
    Complete,
    Active,
    Pending,
    Upcoming,
    Error,
}

/// 来源徽章从这个比例放大进场(craft O2)。
const SOURCE_FROM: f32 = 0.85;
/// 来源徽章和图片进场时的模糊半径(craft O2、M1)。
const ENTER_BLUR: f32 = 4.0;
const STROKE: f32 = 1.5;
const STROKE_STRONG: f32 = 2.0;

/// 标题行左右、上下内边距,箭头边长,步骤图标边长。
fn metrics(size: Size) -> (f32, f32, f32, f32) {
    match size {
        Size::Default => (12.0, 8.0, 16.0, 14.0),
        Size::Compact => (10.0, 6.0, 14.0, 12.0),
    }
}

/// 地址常来自模型:只放行 http(s) 与站内路径,其余当纯文本。
fn safe_href(href: &str) -> bool {
    let scheme = |prefix: &str| {
        href.get(..prefix.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
    };
    let path = href.starts_with('/') && !matches!(href.as_bytes().get(1), Some(b'/' | b'\\'));
    !href.contains(['\t', '\n', '\r']) && (scheme("http://") || scheme("https://") || path)
}

/// 半粗或常规字重;Inter 可变字体的 `wght` 与 `opsz` 一起换。
fn weight(strong: bool) -> SharedString {
    let weight = if strong {
        Weight::SEMIBOLD
    } else {
        Weight::NORMAL
    };
    SharedString::from(format!("\"wght\" {}, \"opsz\" {}", weight.wght, weight.opsz))
}

#[derive(Clone)]
struct Context {
    open: Memo<bool>,
    running: Memo<bool>,
    toggle: Rc<dyn Fn()>,
}

fn context() -> Context {
    use_context::<Context>().expect("ThinkingSteps 的部件要放在 <ThinkingSteps> 里")
}

/// 纯字符串子节点要包进 `text` 才显示。
fn labelled(child: Child) -> AnyElement {
    if child.__is_string() {
        text("").child(child).into_element()
    } else {
        child.into_element()
    }
}

/// 出现时的透明度与缩放,从创建起延后 `delay` 秒。减少动态效果时只淡入。
fn entrance(delay: f32, from: f32, tier: Tier) -> (Rc<AnimatedValue>, Rc<AnimatedValue>) {
    let opacity = Rc::new(animated_value(0.0));
    let grows = from < 1.0 && !reduced_motion();
    let scale = Rc::new(animated_value(if grows { from } else { 1.0 }));
    let wait = delay.max(0.0) * 1000.0;
    Animation::sequence([
        Animation::delay(wait),
        Animation::spring(&opacity, 1.0, tier.spring()),
    ])
    .start();
    if grows {
        Animation::sequence([
            Animation::delay(wait),
            Animation::spring(&scale, 1.0, tier.spring()),
        ])
        .start();
    }
    (opacity, scale)
}

/// 进场从模糊过渡到清晰,同样从创建起延后 `delay` 秒。减少动态效果时不模糊。
fn sharpen(view: View, delay: f32, tier: Tier) -> View {
    if reduced_motion() {
        return view;
    }
    // 过渡只在画过一帧之后的样式变化上播放,下一帧再摘掉模糊
    let sharp = signal(false);
    request_animation_frame(move |_| sharp.set(true));
    view.transition_filter()
        .delay(delay.max(0.0) * 1000.0)
        .ease_spring(tier.spring())
        .style_when(move || !sharp.get(), |style| style.blur(px(ENTER_BLUR)))
}

/// 标题行:文字、`meta` 与展开时转 90° 的箭头。根标题和步骤里的二级折叠共用。
fn disclosure(
    label: impl Fn() -> SharedString + Copy + 'static,
    open: impl Fn() -> bool + Copy + 'static,
    running: impl Fn() -> bool + Copy + 'static,
    meta: impl Fn() -> Option<SharedString> + Copy + 'static,
    pad: impl Fn() -> (f32, f32, f32) + Copy + 'static,
    toggle: impl Fn() + 'static,
) -> View {
    let size = scope_size(|| None);
    let hovered = signal(false);
    let lit = computed(move || open() || hovered.get());
    let rtl = layout_rtl();

    let wash = animated_value(0.0);
    effect(move || {
        let to = if hovered.get() { 1.0 } else { 0.0 };
        untracked(|| {
            fade(&wash, to, Tier::Fast);
        });
    });
    let turned = move || match (open(), rtl) {
        (false, _) => 0.0,
        (true, false) => 90.0,
        (true, true) => -90.0,
    };
    let angle = animated_value(untracked(turned));
    effect(move || {
        let to = turned();
        untracked(|| travel(&angle, to, Tier::Fast));
    });

    let words = move || {
        typed(text(move || label()), TextRole::Body, Weight::NORMAL)
            .font_variation_settings(move || weight(open()))
    };
    let title = view()
        .relative()
        .min_w(px(0.0))
        // 不可见的半粗体占宽,加粗不推动箭头
        .child(
            view().opacity(0.0).accessibility_elements_hidden(true).child(typed(
                text(move || label()),
                TextRole::Body,
                Weight::SEMIBOLD,
            )),
        )
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .child(when(move || !running(), words))
                .child(when(running, move || shimmer(words))),
        );

    color_transition(view())
        .relative()
        .flex_row()
        .flex_shrink_0()
        .items_center()
        .max_w_full()
        .gap(move || -> Length { px(pad().2).into() })
        .px(move || -> Length { px(pad().0).into() })
        .py(move || -> Length { px(pad().1).into() })
        .rounded(radius(|r| r.item))
        .cursor_pointer()
        .role(AccessibilityRole::Button)
        .accessibility_state(move || AccessibilityState {
            expanded: Some(open()),
            ..AccessibilityState::default()
        })
        .focusable(true)
        .focus_visible(|style| {
            style
                .outline(px(1.0))
                .outline_color(color(|p| p.focus_ring))
                .outline_offset(px(0.0))
        })
        .text_color(move || -> AdaptiveColor {
            let palette = palette();
            rgba(if lit.get() {
                palette.foreground
            } else {
                palette.muted_foreground
            })
            .into()
        })
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .on_press(move |_: &PressEvent| toggle())
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(radius(|r| r.item))
                .bg(color(|p| p.hover))
                .bind_opacity(&wash),
        )
        .child(title)
        .child(when(
            move || meta().is_some_and(|meta| !meta.is_empty()),
            move || {
                typed(
                    text(move || meta().unwrap_or_default()),
                    TextRole::Body,
                    Weight::NORMAL,
                )
                .flex_shrink_0()
                .tabular_nums()
                .text_color(color(|p| p.muted_foreground))
            },
        ))
        .child(
            view()
                .flex_shrink_0()
                .accessibility_elements_hidden(true)
                .bind_transform(TransformKind::Rotate, &angle)
                // `when` 只是给图标单独的作用域:线宽和边长不传给别的图标
                .child(when(
                    || true,
                    move || {
                        icon_size_scope(move || metrics(size()).2);
                        let width = stroke_scope();
                        effect(move || {
                            let to = if lit.get() { STROKE_STRONG } else { STROKE };
                            untracked(|| {
                                fade(&width, to, Tier::Fast);
                            });
                        });
                        glyph(if rtl {
                            Glyph::ChevronLeft
                        } else {
                            Glyph::ChevronRight
                        })
                    },
                )),
        )
}

/// 面板:收起后内容保留但隐藏,焦点和读屏都到不了。
fn panel<E: IntoElement + 'static>(
    open: impl Fn() -> bool + 'static,
    content: impl Fn() -> E + 'static,
) -> View {
    view()
        .self_stretch()
        .child(collapse_kept(Tier::Moderate, open, content))
}

/// 面板里的内容区:内边距和次要文字色。
fn body_column() -> View {
    typed(view(), TextRole::Body, Weight::NORMAL)
        .px(px(12.0))
        .pt(px(4.0))
        .pb(px(12.0))
        .text_color(color(|p| p.muted_foreground))
}

/// The props of [`ThinkingSteps`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepsProps {
    /// Controlled open state.
    pub open: Prop<Option<bool>>,
    /// Initial open state while the reader has not toggled it and `running` is unset.
    pub default_open: Prop<Option<bool>>,
    /// Open while running with a shimmering header, collapsing when it turns false.
    pub running: Prop<Option<bool>>,
    /// Control size; omitted, follows the surrounding size setting.
    pub size: Prop<Option<Size>>,
    /// Header and content.
    #[prop(default)]
    pub children: Prop<Children>,
}

#[derive(Debug, Clone, PartialEq, Event)]
pub enum ThinkingStepsEvent {
    /// The reader toggled the header.
    OpenChange(bool),
}

/// A collapsible trace of what the assistant did.
#[component]
pub fn ThinkingSteps(
    props: ThinkingStepsProps,
    cx: Scope<ThinkingStepsEvent>,
) -> impl IntoElement {
    let _ = scope_size(move || props.size.get());
    let manual = signal(None::<bool>);
    let (controlled, running, default_open) = (props.open, props.running, props.default_open);
    let open = computed(move || {
        controlled
            .get()
            .or_else(|| manual.get())
            .or_else(|| running.get())
            .unwrap_or_else(|| default_open.get().unwrap_or(true))
    });
    provide_context(Context {
        open,
        running: computed(move || running.get() == Some(true)),
        toggle: Rc::new(move || {
            let next = !open.get_untracked();
            manual.set(Some(next));
            cx.emit(ThinkingStepsEvent::OpenChange(next));
        }),
    });
    typed(view(), TextRole::Body, Weight::NORMAL)
        .items_start()
        .w(px(320.0))
        .max_w_full()
        .children_each(props.children, |child, _| labelled(child))
}

/// The props of [`ThinkingStepsHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepsHeaderProps {
    /// Header text, `Thinking` when empty.
    #[prop(default)]
    pub children: Prop<SharedString>,
    /// Duration or count after the label.
    pub meta: Prop<Option<SharedString>>,
}

/// The button that opens and closes the trace.
#[component]
pub fn ThinkingStepsHeader(props: ThinkingStepsHeaderProps) -> impl IntoElement {
    let Context {
        open,
        running,
        toggle,
    } = context();
    let size = scope_size(|| None);
    let label = computed(move || {
        let label = props.children.get();
        if label.is_empty() {
            SharedString::from("Thinking")
        } else {
            label
        }
    });
    let meta = computed(move || props.meta.get());
    disclosure(
        move || label.get(),
        move || open.get(),
        move || running.get(),
        move || meta.get(),
        move || {
            let (x, y, ..) = metrics(size());
            (x, y, 10.0)
        },
        move || toggle(),
    )
}

/// The props of [`ThinkingStepsContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepsContentProps {
    /// Reasoning text or steps.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// The collapsible panel under the header.
#[component]
pub fn ThinkingStepsContent(props: ThinkingStepsContentProps) -> impl IntoElement {
    let open = context().open;
    let children = props.children;
    panel(
        move || open.get(),
        move || body_column().children_each(children, |child, _| labelled(child)),
    )
}

/// The props of [`ThinkingStep`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepProps {
    /// What the step did.
    pub label: Prop<SharedString>,
    /// Icon in the rail; a dot when omitted.
    pub icon: Prop<Option<Slot>>,
    /// Show the icon instead of the dot.
    #[prop(default = true)]
    pub show_icon: Prop<bool>,
    /// Second line under the label.
    pub description: Prop<Option<SharedString>>,
    /// Duration or count after the label.
    pub meta: Prop<Option<SharedString>>,
    /// Turns the label into a link; only http(s) and site paths.
    pub href: Prop<Option<SharedString>>,
    /// State of the step.
    #[prop(default)]
    pub status: Prop<ThinkingStepStatus>,
    /// Seconds before the content fades in, 0.08 when omitted.
    pub delay: Prop<Option<f64>>,
    /// The last step draws no connector.
    #[prop(default)]
    pub is_last: Prop<bool>,
    /// Sources, images, details or text.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// One step: the row grows to its height, then the content fades in.
#[component]
pub fn ThinkingStep(props: ThinkingStepProps) -> impl IntoElement {
    let size = scope_size(|| None);
    icon_size_scope(move || metrics(size()).3);
    let status = props.status;
    let shown = computed(move || status.get() != ThinkingStepStatus::Pending);
    let props = Rc::new(props);
    when(shown, move || step(&props))
}

fn step(props: &ThinkingStepProps) -> impl IntoElement + use<> {
    let ThinkingStepProps {
        label,
        icon,
        show_icon,
        description,
        meta,
        href,
        status,
        delay,
        is_last,
        children,
    } = *props;
    let is = move |wanted: ThinkingStepStatus| status.get() == wanted;

    // 第一次可见(量到高度)时撑开,只一次;内容从创建起延后淡入
    let revealed = signal(false);
    let outer = element_ref();
    let (opacity, _) = entrance(
        delay.get_untracked().unwrap_or(0.08) as f32,
        1.0,
        Tier::Slow,
    );

    let mark = move || {
        view()
            .accessibility_elements_hidden(true)
            .style_when(
                move || is(ThinkingStepStatus::Upcoming),
                |style| style.opacity(0.6),
            )
    };
    let dot = move || {
        mark()
            .size(px(14.0))
            .items_center()
            .justify_center()
            .child(view().size(px(6.0)).rounded_full().bg(move || -> AdaptiveColor {
                rgba(faded(palette().muted_foreground, 0.6)).into()
            }))
    };
    let iconic = computed(move || show_icon.get() && icon.get().is_some());
    let rail = view()
        .w(px(14.0))
        .flex_shrink_0()
        .items_center()
        .pt(px(2.0))
        .text_color(color(|p| p.muted_foreground))
        .child(when(iconic, move || {
            mark()
                .style_when(
                    move || is(ThinkingStepStatus::Error),
                    |style| style.text_color(color(|p| p.destructive)),
                )
                .child(view().slot(icon.get_untracked(), |slot| slot))
        }))
        .child(when(move || !iconic.get(), dot))
        .child(when(
            move || !is_last.get(),
            || {
                view()
                    .flex_1()
                    .w(px(1.0))
                    .mt(px(4.0))
                    .bg(move || -> AdaptiveColor { rgba(faded(palette().border, 0.6)).into() })
            },
        ));

    let words = computed(move || {
        let mut words = label.get().to_string();
        if status.get() == ThinkingStepStatus::Active {
            words.push('…');
        }
        SharedString::from(words)
    });
    let weighted = move || {
        typed(text(move || words.get()), TextRole::Body, Weight::SEMIBOLD)
    };
    let link = computed(move || href.get().filter(|href| safe_href(href)));
    let linked = computed(move || link.with(Option::is_some));
    let title = view()
        .min_w(px(0.0))
        .flex_shrink(1.0)
        .child(when(
            move || !linked.get() && status.get() != ThinkingStepStatus::Active,
            move || {
                typed(text(move || words.get()), TextRole::Body, Weight::SEMIBOLD)
                    .font_variation_settings(move || weight(!is(ThinkingStepStatus::Upcoming)))
                    .text_color(move || -> AdaptiveColor {
                        let palette = palette();
                        rgba(match status.get() {
                            ThinkingStepStatus::Upcoming => palette.muted_foreground,
                            ThinkingStepStatus::Error => palette.destructive,
                            _ => palette.foreground,
                        })
                        .into()
                    })
            },
        ))
        .child(when(
            move || !linked.get() && status.get() == ThinkingStepStatus::Active,
            move || shimmer(weighted),
        ))
        .child(when(linked, move || {
            view()
                .self_start()
                .rounded(px(4.0))
                .cursor_pointer()
                .role(AccessibilityRole::Link)
                .label(move || -> SharedString {
                    format!("{} (opens in a new tab)", words.get()).into()
                })
                .focusable(true)
                .focus_visible(|style| {
                    style
                        .outline(px(1.0))
                        .outline_color(color(|p| p.focus_ring))
                        .outline_offset(px(0.0))
                })
                .text_color(color(|p| p.foreground))
                .hover(|style| style.underline())
                .on_press(move |_: &PressEvent| {
                    if let Some(href) = link.get_untracked() {
                        drop(open_url(href.to_string()));
                    }
                })
                .child(weighted())
        }));

    let note = move |value: Prop<Option<SharedString>>| {
        typed(
            text(move || value.get().unwrap_or_default()),
            TextRole::Body,
            Weight::NORMAL,
        )
        .text_color(color(|p| p.muted_foreground))
    };
    let filled = |value: Prop<Option<SharedString>>| {
        move || value.get().is_some_and(|value| !value.is_empty())
    };
    let column = view()
        .flex_1()
        .min_w(px(0.0))
        .gap(px(4.0))
        .child(
            view()
                .flex_row()
                .items_baseline()
                .gap(px(8.0))
                .child(title)
                .child(when(filled(meta), move || {
                    note(meta).flex_shrink_0().tabular_nums()
                })),
        )
        .child(when(filled(description), move || note(description)))
        .children_each(children, |child, _| labelled(child));

    view()
        .element_ref(&outer)
        .overflow_hidden()
        .h(move || -> Length {
            if revealed.get() {
                auto().into()
            } else {
                px(0.0).into()
            }
        })
        .child(
            view()
                .flex_shrink_0()
                .on_layout(move |bounds: &Bounds<Points>| {
                    // 面板收着时量到 0,等展开后再撑开
                    if !revealed.get_untracked() && bounds.size.height.0 > 0.0 {
                        if !reduced_motion() {
                            outer.animate_layout(Tier::Slow.layout());
                        }
                        revealed.set(true);
                    }
                })
                .child(
                    view()
                        .flex_row()
                        .gap(px(10.0))
                        .px(px(8.0))
                        .py(px(6.0))
                        .rounded(radius(|r| r.item))
                        .bind_opacity(&*opacity)
                        .child(rail)
                        .child(column),
                ),
        )
}

/// The props of [`ThinkingStepDetails`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepDetailsProps {
    /// Label of the toggle.
    pub summary: Prop<SharedString>,
    /// One caption line each.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Initially open.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Content after the lines.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A second level of disclosure inside a step.
#[component]
pub fn ThinkingStepDetails(props: ThinkingStepDetailsProps) -> impl IntoElement {
    let ThinkingStepDetailsProps {
        summary,
        details,
        default_open,
        children,
    } = props;
    let open = signal(default_open.get_untracked());
    let rtl = layout_rtl();
    let header = disclosure(
        move || summary.get(),
        move || open.get(),
        || false,
        || None,
        || (12.0, 4.0, 6.0),
        move || open.update(|open| *open = !*open),
    );
    let content = panel(
        move || open.get(),
        move || {
            body_column()
                .pt(px(2.0))
                .gap(px(2.0))
                .child(each(
                    move || details.get().into_iter().enumerate().collect::<Vec<_>>(),
                    |(index, _)| *index,
                    |line, _| {
                        typed(
                            text(move || line.get().1),
                            TextRole::Caption,
                            Weight::NORMAL,
                        )
                    },
                ))
                .children_each(children, |child, _| labelled(child))
        },
    );
    let outer = view().items_start().mt(px(4.0)).child(header).child(content);
    // 让按钮文字与步骤标签对齐
    if rtl {
        outer.mr(px(-12.0))
    } else {
        outer.ml(px(-12.0))
    }
}

/// The props of [`ThinkingStepSources`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepSourcesProps {
    /// `ThinkingStepSource` badges.
    #[prop(default)]
    pub children: Prop<Children>,
}

/// A wrapping row of source badges.
#[component]
pub fn ThinkingStepSources(props: ThinkingStepSourcesProps) -> impl IntoElement {
    view()
        .flex_row()
        .flex_wrap()
        .gap(px(6.0))
        .mt(px(4.0))
        .children_each(props.children, |child, _| labelled(child))
}

/// The props of [`ThinkingStepSource`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepSourceProps {
    /// Badge color.
    #[prop(default)]
    pub color: Prop<BadgeColor>,
    /// Seconds before it appears.
    #[prop(default)]
    pub delay: Prop<f64>,
    /// Source name.
    #[prop(default)]
    pub children: Prop<SharedString>,
}

/// A source the step used, as a compact badge.
#[component]
pub fn ThinkingStepSource(props: ThinkingStepSourceProps) -> impl IntoElement {
    let delay = props.delay.get_untracked() as f32;
    let (opacity, scale) = entrance(delay, SOURCE_FROM, Tier::Moderate);
    let wrapper = view()
        .min_w(px(0.0))
        .max_w_full()
        .bind_opacity(&*opacity)
        .bind_transform(TransformKind::Scale, &*scale)
        .child(
            badge()
                .size(Some(Size::Compact))
                .color(props.color)
                .child(text(props.children)),
        );
    sharpen(wrapper, delay, Tier::Moderate)
}

/// The props of [`ThinkingStepImage`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ThinkingStepImageProps {
    /// Image address.
    pub src: Prop<SharedString>,
    /// Text for assistive technologies.
    #[prop(default)]
    pub alt: Prop<SharedString>,
    /// Line under the image.
    pub caption: Prop<Option<SharedString>>,
    /// Seconds before it appears.
    #[prop(default)]
    pub delay: Prop<f64>,
}

/// An image a step produced or looked at.
#[component]
pub fn ThinkingStepImage(props: ThinkingStepImageProps) -> impl IntoElement {
    let ThinkingStepImageProps {
        src,
        alt,
        caption,
        delay,
    } = props;
    let delay = delay.get_untracked() as f32;
    let (opacity, _) = entrance(delay, 1.0, Tier::Moderate);
    // 量到原图尺寸后按它的宽高比占位
    let ratio = signal(None::<f32>);
    let outer = element_ref();
    let figure = view()
        .element_ref(&outer)
        .gap(px(4.0))
        .mt(px(6.0))
        .bind_opacity(&*opacity)
        .child(
            view()
                .relative()
                .w_full()
                .max_w(px(200.0))
                .overflow_hidden()
                .rounded(radius(|r| r.container))
                .child(
                    image(move || ImageSrc::from(src.get()))
                        .w_full()
                        .style_when(
                            move || ratio.get().is_none(),
                            |style| style.h(px(0.0)),
                        )
                        .aspect_ratio(move || ratio.get().unwrap_or(1.0))
                        .object_fit(ResizeMode::Cover)
                        .label(alt)
                        .on_load(move |size: &nsh_core::Size<DevicePixels>| {
                            if size.height.0 > 0 {
                                // 图片常在步骤撑开途中才量到尺寸,接着撑开,不要一下跳到全高
                                if !reduced_motion() && ratio.get_untracked().is_none() {
                                    outer.animate_layout(Tier::Slow.layout());
                                }
                                ratio.set(Some(size.width.0 as f32 / size.height.0 as f32));
                            }
                        }),
                )
                .child(
                    view()
                        .absolute()
                        .inset(px(0.0))
                        .pointer_events(PointerEvents::None)
                        .rounded(radius(|r| r.container))
                        .border_1()
                        .border_color(|| -> AdaptiveColor {
                            rgba(if is_dark() { 0xFFFF_FF1A } else { 0x0000_001A }).into()
                        }),
                ),
        )
        .child(when(
            move || caption.get().is_some_and(|caption| !caption.is_empty()),
            move || {
                typed(
                    text(move || caption.get().unwrap_or_default()),
                    TextRole::Caption,
                    Weight::NORMAL,
                )
                .text_color(color(|p| p.muted_foreground))
            },
        ));
    sharpen(figure, delay, Tier::Moderate)
}
