//! `CodeBlock`:代码或命令输出,带复制按钮、内置高亮、行号和可滚动的内容区。
//! 手感记录见 `components/code-block/craft.md`。
//!
//! ```ignore
//! CodeBlock::new("greeting", "const a = 1;").language("ts").line_numbers(true)
//! ```
//!
//! gpui 写剪贴板没有失败回报,所以没有网页版的"复制失败"状态。

use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::{Scrollbar, ScrollbarMode};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, ClipboardItem, Context, ElementId, HighlightStyle, Hsla, KeyDownEvent,
    Pixels, Role, ScrollHandle, SharedString, StyleRefinement, StyledText, Task, Window, canvas,
    div, fill, linear_color_stop, linear_gradient, point, px, size,
};

use crate::button::{Button, ButtonSize, ButtonVariant};
use crate::code_tokenizer::{CodeToken, token_lines, tokenize};
use crate::glyphs::{Glyph, glyph};
use crate::primitives::{TextExt as _, TextRole, Tier, Weight, swap, wheel_area};
use crate::theme::{ActiveZx as _, ZxSize, color, color_alpha, resolve_size, surface_level};
use crate::tooltip::Tooltip;

/// 复制结果保留时长。
const RESULT: Duration = Duration::from_millis(2000);
/// 边缘渐隐长度。
const FADE: f32 = 48.0;
/// 方向键一次滚动的距离。
const STEP: f32 = 40.0;
/// 默认字体里一个数字占字号的比例。
const DIGIT_ADVANCE: f32 = 0.6;

type CopyHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// 代码块。`id` 在同一层级里唯一。给了子元素时用它代替内置高亮。
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    code: SharedString,
    language: Option<SharedString>,
    title: Option<SharedString>,
    highlight: bool,
    line_numbers: bool,
    wrap: bool,
    hide_header: bool,
    max_height: Option<Pixels>,
    size: Option<ZxSize>,
    style: StyleRefinement,
    on_copy: Option<CopyHandler>,
    children: Vec<AnyElement>,
}

impl CodeBlock {
    pub fn new(id: impl Into<ElementId>, code: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            language: None,
            title: None,
            highlight: true,
            line_numbers: false,
            wrap: false,
            hide_header: false,
            max_height: None,
            size: None,
            style: StyleRefinement::default(),
            on_copy: None,
            children: Vec::new(),
        }
    }

    pub fn language(mut self, language: impl Into<SharedString>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// 头部标题,优先于语言名。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// 默认开。
    pub fn highlight(mut self, highlight: bool) -> Self {
        self.highlight = highlight;
        self
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    /// 长行换行;默认横向滚动。
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// 去掉头部,复制按钮浮在右上角。
    pub fn hide_header(mut self, hide: bool) -> Self {
        self.hide_header = hide;
        self
    }

    pub fn max_height(mut self, height: impl Into<Option<Pixels>>) -> Self {
        self.max_height = height.into();
        self
    }

    pub fn size(mut self, size: impl Into<Option<ZxSize>>) -> Self {
        self.size = size.into();
        self
    }

    /// 写入剪贴板后调用。
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_copy = Some(Rc::new(handler));
        self
    }
}

impl Styled for CodeBlock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for CodeBlock {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// 一行(没有行号时是整段):文字与相对它起点的 token。
type Row = (SharedString, Vec<CodeToken>);

struct Lines {
    code: SharedString,
    language: Option<SharedString>,
    numbered: bool,
    rows: Rc<Vec<Row>>,
}

fn rows(code: &SharedString, language: Option<&str>, numbered: bool) -> Vec<Row> {
    let source = if numbered {
        code.strip_suffix('\n').unwrap_or(code)
    } else {
        code
    };
    let tokens = tokenize(source, language);
    if !numbered {
        let text = if source.len() == code.len() {
            code.clone()
        } else {
            SharedString::from(source.to_owned())
        };
        return vec![(text, tokens)];
    }
    token_lines(source, &tokens)
        .into_iter()
        .map(|(range, mut line)| {
            for token in &mut line {
                token.range = token.range.start - range.start..token.range.end - range.start;
            }
            (SharedString::from(source[range].to_owned()), line)
        })
        .collect()
}

fn highlights(tokens: &[CodeToken], dark: bool) -> Vec<(Range<usize>, HighlightStyle)> {
    tokens
        .iter()
        .filter_map(|token| {
            let style = HighlightStyle {
                color: Some(color(token.kind.color(dark)? << 8 | 0xFF)),
                ..Default::default()
            };
            Some((token.range.clone(), style))
        })
        .collect()
}

#[derive(Default)]
struct CopyState {
    copied: bool,
    /// 每次复制加一:已经显示对勾时再复制,对勾重新描画。
    count: usize,
    /// 气泡里的文字。到期时不换,免得退场途中变字。
    confirmed: bool,
    /// 指针停在按钮上时气泡保持打开。
    wanted: bool,
    reset: Option<Task<()>>,
}

impl CopyState {
    fn copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copied = true;
        self.confirmed = true;
        self.count += 1;
        self.reset = Some(cx.spawn_in(window, async move |state, cx| {
            cx.background_executor().timer(RESULT).await;
            let _ = state.update(cx, |state, cx| {
                state.copied = false;
                state.reset = None;
                if !state.wanted {
                    state.confirmed = false;
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

/// 对勾,80ms 描出来。坐标在 `viewBox="2 4 20 16"` 里。
#[derive(IntoElement)]
struct Check {
    count: usize,
}

impl RenderOnce for Check {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::NamedInteger("zx-code-check".into(), self.count as u64);
        let started = window.use_keyed_state(id, cx, |_, cx| cx.background_executor().now());
        let elapsed = cx
            .background_executor()
            .now()
            .saturating_duration_since(*started.read(cx));
        let progress = if cx.reduce_motion() {
            1.0
        } else {
            (elapsed.as_secs_f32() / Tier::Fast.token().duration.as_secs_f32()).min(1.0)
        };
        if progress < 1.0 {
            window.request_animation_frame();
        }
        div()
            .debug_selector(|| "zx-code-check".into())
            .w(px(14.))
            .h(px(11.2))
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| paint_check(progress, bounds, window),
                )
                .size_full(),
            )
    }
}

fn paint_check(progress: f32, bounds: Bounds<Pixels>, window: &mut Window) {
    let scale = f32::from(bounds.size.width) / 20.0;
    let at = |x: f32, y: f32| bounds.origin + point(px((x - 2.0) * scale), px((y - 4.0) * scale));
    // 两段长度:4√2 与 8√2。
    let drawn = progress * 3.0;
    let first = drawn.min(1.0);
    let mut path = gpui_kit::PathBuilder::stroke(px(2.0 * scale));
    path.move_to(at(6.0, 12.0));
    path.line_to(at(6.0 + 4.0 * first, 12.0 + 4.0 * first));
    if drawn > 1.0 {
        let second = (drawn - 1.0) / 2.0;
        path.line_to(at(10.0 + 8.0 * second, 16.0 - 8.0 * second));
    }
    let color = window.text_style().color;
    if progress > 0.0
        && let Ok(path) = path.build()
    {
        window.paint_path(path, color);
    }
}

/// 有内容可滚的那一侧淡到底色。
fn fades(scroll: &ScrollHandle, surface: Hsla, vertical: bool) -> impl IntoElement {
    let scroll = scroll.clone();
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let (offset, max, length) = if vertical {
                (scroll.offset().y, scroll.max_offset().y, bounds.size.height)
            } else {
                (scroll.offset().x, scroll.max_offset().x, bounds.size.width)
            };
            let scrolled = f32::from(-offset);
            let left = f32::from(max) - scrolled;
            let span = FADE.min(f32::from(length));
            for (amount, end) in [(scrolled, false), (left, true)] {
                if amount <= 0.5 {
                    continue;
                }
                let strength = (amount / FADE).min(1.0);
                let start = if end { f32::from(length) - span } else { 0.0 };
                let area = if vertical {
                    Bounds::new(
                        bounds.origin + point(px(0.), px(start)),
                        size(bounds.size.width, px(span)),
                    )
                } else {
                    Bounds::new(
                        bounds.origin + point(px(start), px(0.)),
                        size(px(span), bounds.size.height),
                    )
                };
                let solid = surface.opacity(strength);
                let clear = surface.opacity(0.0);
                let (from, to) = if end { (clear, solid) } else { (solid, clear) };
                let angle = if vertical { 180. } else { 90. };
                window.paint_quad(fill(
                    area,
                    linear_gradient(
                        angle,
                        linear_color_stop(from, 0.),
                        linear_color_stop(to, 1.),
                    ),
                ));
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn scroll_by_key(scroll: &ScrollHandle, key: &str) -> bool {
    let max = scroll.max_offset();
    let page = (scroll.bounds().size.height - px(FADE)).max(px(STEP));
    let mut offset = scroll.offset();
    match key {
        "up" => offset.y += px(STEP),
        "down" => offset.y -= px(STEP),
        "left" => offset.x += px(STEP),
        "right" => offset.x -= px(STEP),
        "pageup" => offset.y += page,
        "pagedown" => offset.y -= page,
        "home" => offset.y = px(0.),
        "end" => offset.y = -max.y,
        _ => return false,
    }
    offset.x = offset.x.clamp(-max.x, px(0.));
    offset.y = offset.y.clamp(-max.y, px(0.));
    scroll.set_offset(offset);
    true
}

impl RenderOnce for CodeBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        window.with_id(id, |window| code_block(self, window, cx))
    }
}

fn code_block(
    block: CodeBlock,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement + use<> {
    let CodeBlock {
        id,
        code,
        language,
        title,
        highlight,
        line_numbers,
        wrap,
        hide_header,
        max_height,
        size: own_size,
        style,
        on_copy,
        children,
    } = block;
    let zx = resolve_size(own_size, cx);
    let radius = cx.zx().radii().item;
    let dark = cx.zx().is_dark();
    let colors = cx.zx().colors();
    let foreground = color(colors.foreground);
    let muted = color(colors.muted_foreground);
    let focus_color = color(colors.focus_ring);
    let overlay = colors.overlay;
    let tint = color_alpha(colors.foreground, 0.07);
    let surface = color(colors.surface(surface_level())).blend(tint);

    // 只在内容或语言变化时重新分词。
    let spoken = highlight.then(|| language.clone()).flatten();
    let cache = window.use_keyed_state("zx-code-lines", cx, |_, _| Lines {
        rows: Rc::new(rows(&code, spoken.as_deref(), line_numbers)),
        code: code.clone(),
        language: spoken.clone(),
        numbered: line_numbers,
    });
    let lines = cache.update(cx, |cache, _| {
        if cache.code != code || cache.language != spoken || cache.numbered != line_numbers {
            cache.rows = Rc::new(rows(&code, spoken.as_deref(), line_numbers));
            cache.code = code.clone();
            cache.language = spoken.clone();
            cache.numbered = line_numbers;
        }
        cache.rows.clone()
    });

    let scroll = window
        .use_keyed_state("zx-code-scroll", cx, |_, _| ScrollHandle::new())
        .read(cx)
        .clone();
    let focus = window
        .use_keyed_state("zx-code-focus", cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let ringed = focus.is_focused(window) && window.last_input_was_keyboard();

    let state = window.use_keyed_state("zx-code-copy", cx, |_, _| CopyState::default());
    let (copied, count, confirmed, wanted) = {
        let state = state.read(cx);
        (state.copied, state.count, state.confirmed, state.wanted)
    };
    let copy_state = state.clone();
    let text = code.clone();
    let button = Button::new("zx-code-copy")
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::IconCompact)
        .label("Copy code")
        .w(px(24.))
        .h(px(24.))
        .on_click(move |_, window, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
            copy_state.update(cx, |state, cx| state.copy(window, cx));
            if let Some(on_copy) = &on_copy {
                on_copy(window, cx);
            }
        })
        .child(swap(
            "zx-code-icon",
            (copied, if copied { count } else { 0 }),
            |&(copied, count): &(bool, usize)| {
                if copied {
                    Check { count }.into_any_element()
                } else {
                    div()
                        .debug_selector(|| "zx-code-copy-icon".into())
                        .child(glyph(Glyph::Copy).size(px(14.)))
                        .into_any_element()
                }
            },
        ));
    let wanted_state = state.clone();
    let mut tooltip = Tooltip::new("zx-code-tip")
        .content(if confirmed { "Copied" } else { "Copy" })
        .on_open_change(move |open, _, cx| {
            wanted_state.update(cx, |state, cx| {
                state.wanted = open;
                cx.notify();
            })
        });
    // 点击会关掉气泡;结果显示期间指针还在时保持打开。
    if copied && wanted {
        tooltip = tooltip.open(true);
    }
    let copy = div().flex_none().child(tooltip.child(button)).children(copied.then(|| {
        div()
            .id("zx-code-status")
            .test_support()
            .role(Role::Status)
            .aria_label("Copied")
            .absolute()
            .size(px(1.))
    }));
    let mut copy = Some(copy);

    let (header_height, inset) = match zx {
        ZxSize::Default => (36.0, 12.0),
        ZxSize::Compact => (32.0, 11.0),
    };
    let header = (!hide_header).then(|| {
        div()
            .debug_selector(|| "zx-code-header".into())
            .flex_none()
            .h(px(header_height))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .pl(px(inset))
            .pr(px(6.))
            .child(
                div()
                    .debug_selector(|| "zx-code-title".into())
                    .min_w_0()
                    .truncate()
                    .text_color(muted)
                    .children(title.or(language)),
            )
            .children(copy.take())
    });

    let caption = TextRole::Caption.metrics(zx);
    let pad_y = inset * 0.75;
    let content = if !children.is_empty() {
        div().children(children)
    } else if line_numbers {
        let digits = lines.len().to_string().len();
        let gutter = digits as f32 * caption.size * DIGIT_ADVANCE;
        div().flex().flex_col().children(lines.iter().enumerate().map(|(index, (text, tokens))| {
            div()
                .flex()
                .items_start()
                .min_h(px(caption.line_height))
                .child(
                    div()
                        .debug_selector(move || format!("zx-code-number-{}", index + 1))
                        .flex_none()
                        .w(px(gutter.ceil()))
                        .mr(px(16.))
                        .flex()
                        .justify_end()
                        .text_color(muted)
                        .child((index + 1).to_string()),
                )
                .child(
                    div()
                        .debug_selector(move || format!("zx-code-line-{}", index + 1))
                        .when(wrap, |line| line.flex_1().min_w_0())
                        .when(!wrap, |line| line.flex_none())
                        .child(
                            StyledText::new(text.clone())
                                .with_highlights(highlights(tokens, dark)),
                        ),
                )
        }))
    } else {
        div().children(lines.iter().map(|(text, tokens)| {
            StyledText::new(text.clone()).with_highlights(highlights(tokens, dark))
        }))
    };
    let content = content
        .debug_selector(|| "zx-code-content".into())
        .flex_none()
        .px(px(inset))
        .pb(px(pad_y))
        .when(hide_header, |content| content.pt(px(pad_y)).pr(px(40.)))
        .when(wrap, |content| content.w_full().min_w_0())
        .when(!wrap, |content| content.min_w_full().whitespace_nowrap());

    let key_scroll = scroll.clone();
    let click_focus = focus.clone();
    let body = div()
        .relative()
        .min_h_0()
        .child(
            div()
                .id("zx-code-body")
                .test_support()
                .track_focus(&focus)
                .track_scroll(&scroll)
                .role(Role::Group)
                .aria_label("Code")
                .overflow_scroll()
                .flex()
                .flex_col()
                .items_start()
                .when_some(max_height, |body, height| body.max_h(height))
                .on_mouse_down(gpui_kit::MouseButton::Left, move |_, window, cx| {
                    click_focus.focus(window, cx);
                })
                .on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if !event.keystroke.modifiers.modified()
                        && scroll_by_key(&key_scroll, &event.keystroke.key)
                    {
                        cx.stop_propagation();
                        window.refresh();
                    }
                })
                .child(content),
        )
        .child(fades(&scroll, surface, max_height.is_some()))
        .child(wheel_area(&scroll))
        .child(
            div().absolute().top_0().left_0().size_full().child(
                Scrollbar::new(&scroll)
                    .id("zx-code-scrollbar")
                    .mode(ScrollbarMode::Hover)
                    .styles(move |styles| {
                        styles
                            .track(|track| track.width(px(10.)).bg(color_alpha(overlay, 0.)))
                            .thumb(|thumb| {
                                thumb
                                    .width(px(4.))
                                    .inset(px(2.))
                                    .radius(px(3.))
                                    .bg(color_alpha(overlay, 0.08))
                            })
                            .thumb_hover(|thumb| thumb.width(px(6.)).bg(color_alpha(overlay, 0.12)))
                            .thumb_active(|thumb| thumb.width(px(6.)).bg(color_alpha(overlay, 0.16)))
                    }),
            ),
        )
        .children(ringed.then(|| {
            div()
                .debug_selector(|| "zx-code-focus".into())
                .absolute()
                .top(px(1.))
                .bottom(px(1.))
                .left(px(1.))
                .right(px(1.))
                .border_1()
                .border_color(focus_color)
                .rounded(px((radius - 1.0).max(0.0)))
        }));

    let mut root = div()
        .id(id)
        .test_support()
        .relative()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(px(radius))
        .bg(tint)
        .zx_text(TextRole::Caption, zx)
        .zx_weight(Weight::Normal)
        .text_color(foreground)
        .children(header)
        .child(body.zx_mono())
        .children(copy.take().map(|copy| div().absolute().top(px(6.)).right(px(6.)).child(copy)));
    root.style().refine(&style);
    root
}
