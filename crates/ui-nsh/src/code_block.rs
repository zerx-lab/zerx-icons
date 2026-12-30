//! `CodeBlock`:代码或命令输出,带复制按钮、内置高亮、行号和可滚动的内容区。
//! 手感记录见 `components/code-block/craft.md`。
//!
//! 边缘渐隐与滚动条用原生滚动视图的;聚焦后的方向键、翻页键由这里处理。

use std::time::Duration;

use nsh_core::element::{
    ClipboardWrite, Owner, Scroll, Spawned, StyleRefinement, set_clipboard_text, set_timeout,
};
use nsh_core::prelude::*;
use nsh_core::{FadingEdge, LiveRegion};

use crate::button::{ButtonSize, ButtonVariant, button};
use crate::code_tokenizer::{CodeToken, CodeTokenType, token_lines, tokenize};
use crate::field::faded;
use crate::glyphs::{Glyph, glyph_with};
use crate::input_copy::{CHECK, CROSS, drawn};
use crate::primitives::swap;
use crate::theme::{Size, color, palette, radius, scope_size};
use crate::tokens::FontWeight as Weight;
use crate::tooltip::tooltip;
use crate::typography::{MONO, TextRole, type_role, typed};

#[cfg(test)]
mod tests;

/// 复制结果停留的时间。
const RESET: Duration = Duration::from_millis(2000);
const ICON: f32 = 14.0;
const COPY_BUTTON: f32 = 24.0;
/// 渐隐长度。
const FADE: f32 = 48.0;
/// 方向键横向一步。
const STEP: f32 = 40.0;
const GUTTER_GAP: f32 = 16.0;

/// 把分好的词拼成一段上色文字;字体与换行由外层决定。
pub(crate) fn code_spans(source: &str, tokens: &[CodeToken]) -> impl IntoElement + use<> {
    text("").children(tokens.iter().map(|token| {
        let piece = text(source[token.range.clone()].to_owned());
        if token.kind == CodeTokenType::Plain {
            piece
        } else {
            piece.text_color(color(token.kind.pick()))
        }
    }))
}

/// The props of [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    /// Plain source. Shown when there are no children and always what gets copied.
    pub code: Prop<SharedString>,
    /// Header label and highlighting grammar: ts, tsx, json, bash, css, html, rust or python.
    #[prop(default)]
    pub language: Prop<SharedString>,
    /// Header text in place of the language, such as a file name.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Color the code with the built-in tokenizer.
    #[prop(default = true)]
    pub highlight: Prop<bool>,
    /// Your own highlighted content in place of the built-in rendering.
    #[prop(default)]
    pub children: Prop<Children>,
    /// Number the lines. Ignored with children.
    #[prop(default)]
    pub line_numbers: Prop<bool>,
    /// Wrap long lines instead of scrolling sideways.
    #[prop(default)]
    pub wrap: Prop<bool>,
    /// Height cap of the body in pixels; taller code scrolls.
    pub max_height: Prop<Option<f32>>,
    /// Drop the header; the copy button floats at the top right.
    #[prop(default)]
    pub hide_header: Prop<bool>,
    /// Size step. Omitted, follows the surrounding size setting.
    #[prop(default)]
    pub size: Prop<Option<Size>>,
}

/// The events of a [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockEvent {
    /// The code reached the clipboard.
    Copy,
}

/// Code or command output with a copy button, highlighting, line numbers and a
/// scrolling body.
#[component]
pub fn CodeBlock(props: CodeBlockProps, cx: Scope<CodeBlockEvent>) -> impl IntoElement {
    let size = scope_size(move || props.size.get());
    let code = props.code;
    let language = props.language;
    let title = props.title;
    let hide_header = props.hide_header;
    let copied = move || cx.emit(CodeBlockEvent::Copy);
    let heading = move || {
        let title = title.get();
        if title.is_empty() {
            language.get()
        } else {
            title
        }
    };
    view()
        .relative()
        .w_full()
        .min_w(px(0.0))
        .overflow_hidden()
        .rounded(radius(|r| r.item))
        .bg(move || -> AdaptiveColor { rgba(faded(palette().foreground, 0.07)).into() })
        .text_color(color(|p| p.foreground))
        .child(when(
            move || !hide_header.get(),
            move || {
                view()
                    .flex_row()
                    .flex_shrink_0()
                    .items_center()
                    .gap(px(8.0))
                    .h(move || -> Length {
                        px(match size() {
                            Size::Default => 36.0,
                            Size::Compact => 32.0,
                        })
                        .into()
                    })
                    .pl(move || -> Length { px(type_role(TextRole::Caption).size).into() })
                    .pr(px(6.0))
                    .child(
                        typed(text(heading), TextRole::Caption, Weight::NORMAL)
                            .text_color(color(|p| p.muted_foreground))
                            .flex_1()
                            .min_w(px(0.0))
                            .truncate(),
                    )
                    .child(copy_button(code, copied))
            },
        ))
        .child(body(props))
        .child(when(
            move || hide_header.get(),
            move || {
                view()
                    .absolute()
                    .top(px(6.0))
                    .right(px(6.0))
                    .child(copy_button(code, copied))
            },
        ))
}

/// 代码区:固定从左到右,纵向滚动套横向滚动;换行时只有纵向。
fn body(props: CodeBlockProps) -> impl IntoElement {
    let CodeBlockProps {
        code,
        language,
        highlight,
        children,
        line_numbers,
        wrap,
        max_height,
        hide_header,
        ..
    } = props;
    let vertical = element_ref();
    let horizontal = element_ref();
    let height = signal(0.0_f32);
    let custom = computed(move || !children.get().is_empty());
    let content = move || {
        view()
            .flex_shrink_0()
            .select_text()
            .pl(move || -> Length { px(type_role(TextRole::Caption).size).into() })
            .pr(move || -> Length {
                px(if hide_header.get() {
                    40.0
                } else {
                    type_role(TextRole::Caption).size
                })
                .into()
            })
            .pt(move || -> Length {
                px(if hide_header.get() {
                    0.75 * type_role(TextRole::Caption).size
                } else {
                    0.0
                })
                .into()
            })
            .pb(move || -> Length { px(0.75 * type_role(TextRole::Caption).size).into() })
            .child(dynamic(move || {
                if custom.get() {
                    return view().child(children).into_element();
                }
                let source = code.get();
                let numbered = line_numbers.get();
                let source = match source.strip_suffix('\n') {
                    Some(trimmed) if numbered => trimmed,
                    _ => &source,
                };
                let grammar = language.get();
                let tokens = tokenize(source, highlight.get().then_some(&*grammar));
                if !numbered {
                    return code_spans(source, &tokens).into_element();
                }
                rows(source, &tokens).into_element()
            }))
    };
    let scroller = dynamic(move || {
        let fade = |on: bool| FadingEdge::both(px(if on { FADE } else { 0.0 }));
        let outer: Scroll = scroll()
            .element_ref(&vertical)
            .max_h(move || -> Length { max_height.get().map_or(auto().into(), |h| px(h).into()) })
            .fading_edge_length(move || fade(max_height.get().is_some()));
        if wrap.get() {
            outer.child(content())
        } else {
            outer.child(
                scroll()
                    .horizontal()
                    .element_ref(&horizontal)
                    .flex_shrink_0()
                    .fading_edge_length(move || fade(max_height.get().is_none()))
                    .child(content().whitespace_nowrap()),
            )
        }
    });
    let on_key = move |event: &KeyEvent| {
        let line = type_role(TextRole::Caption).line_height;
        let page = (height.get_untracked() - line).max(line);
        let by = |x: f32, y: f32| point(px(x), px(y));
        match &*event.key {
            "ArrowUp" => vertical.scroll_by(by(0.0, -line)),
            "ArrowDown" => vertical.scroll_by(by(0.0, line)),
            "PageUp" => vertical.scroll_by(by(0.0, -page)),
            "PageDown" => vertical.scroll_by(by(0.0, page)),
            "ArrowLeft" => horizontal.scroll_by(by(-STEP, 0.0)),
            "ArrowRight" => horizontal.scroll_by(by(STEP, 0.0)),
            "Home" => vertical.scroll_to(by(0.0, 0.0), false),
            "End" => vertical.scroll_to_end(false),
            _ => {}
        }
    };
    typed(view(), TextRole::Caption, Weight::NORMAL)
        .font_family(MONO.family)
        .direction(LayoutDirection::Ltr)
        .role(AccessibilityRole::Group)
        .label("Code")
        .focusable(true)
        .focus_visible(ring)
        .on_key_down(on_key)
        .on_layout(move |bounds: &Bounds<Points>| height.set(bounds.size.height.0))
        .child(scroller)
}

fn ring(style: StyleRefinement) -> StyleRefinement {
    style
        .outline(px(1.0))
        .outline_color(color(|p| p.focus_ring))
        .outline_offset(px(-1.0))
}

/// 带行号的逐行排版:续行对齐在代码列内;行号不可选中、读屏忽略。
fn rows(source: &str, tokens: &[CodeToken]) -> impl IntoElement + use<> {
    let lines = token_lines(source, tokens);
    let digits = lines.len().to_string().len();
    view().children(lines.into_iter().enumerate().map(|(index, (_, line))| {
        view()
            .flex_row()
            .items_start()
            .min_h(move || -> Length { px(type_role(TextRole::Caption).line_height).into() })
            .child(
                text(format!("{:>digits$}", index + 1))
                    .flex_shrink_0()
                    .mr(px(GUTTER_GAP))
                    .text_color(color(|p| p.muted_foreground))
                    .tabular_nums()
                    .select_none()
                    .accessibility_elements_hidden(true),
            )
            .child(view().flex_1().min_w(px(0.0)).child(code_spans(source, &line)))
    }))
}

/// 复制按钮、它的提示,以及只给读屏的结果播报。
fn copy_button(code: Prop<SharedString>, copied: impl Fn() + Copy + 'static) -> impl IntoElement {
    // `true` 是写入成功
    let result = signal(None::<bool>);
    // 淡出时保持原结果,序号让每次复制都重新描画
    let mark = signal((true, 0_u32));
    let tip = signal(SharedString::from("Copy"));
    let engaged = signal(false);
    let announcement = signal(SharedString::default());
    let latest = stored(0_u32);
    let timer: Stored<Option<Spawned<()>>> = stored(None);
    let owner = Owner::current();
    let copy = move || {
        engaged.set(true);
        let seq = latest.with(|seq| {
            *seq += 1;
            *seq
        });
        let answer = set_clipboard_text(code.get_untracked().to_string());
        let owner = owner.clone();
        spawn(async move {
            let written = answer.await != ClipboardWrite::Failed;
            if latest.with(|latest| *latest != seq) {
                return;
            }
            let said = SharedString::from(if written { "Copied" } else { "Copy failed" });
            result.set(Some(written));
            mark.set((written, seq));
            tip.set(said.clone());
            announcement.set(said);
            if let Some(task) = timer.with(Option::take) {
                task.cancel();
            }
            let task = owner.run(|| {
                set_timeout(RESET, move || {
                    result.set(None);
                    tip.set("Copy".into());
                    announcement.set(SharedString::default());
                })
            });
            timer.with(|slot| *slot = Some(task));
            if written {
                copied();
            }
        });
    };
    let icon = swap(
        move || result.get().is_some(),
        glyph_with(Glyph::Copy, Some(ICON), None),
        dynamic(move || {
            let (written, seq) = mark.get();
            (seq > 0).then(|| {
                view()
                    .style_when(
                        move || !written,
                        |s| s.text_color(color(|p| p.destructive)),
                    )
                    .test_id(if written { "code-copied" } else { "code-failed" })
                    .child(drawn(
                        if written { CHECK } else { CROSS },
                        signal(false),
                        true,
                    ))
            })
        }),
    );
    view()
        .flex_shrink_0()
        .on_mouse_leave(move |_: &MouseEvent| engaged.set(false))
        .child(
            tooltip()
                .content(move || tip.get())
                .open(move || (result.get().is_some() && engaged.get()).then_some(true))
                .child(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .size(Some(ButtonSize::IconCompact))
                        .label(Some(SharedString::from("Copy code")))
                        .on_click(copy)
                        .child(icon)
                        .w(px(COPY_BUTTON))
                        .h(px(COPY_BUTTON)),
                ),
        )
        .child(
            view()
                .absolute()
                .w(px(1.0))
                .h(px(1.0))
                .overflow_hidden()
                .role(AccessibilityRole::Status)
                .accessibility_live_region(|| LiveRegion::Polite)
                .label(move || announcement.get()),
        )
}
