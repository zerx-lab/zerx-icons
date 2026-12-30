//! `CodeBlock` 的行为:复制全文、行号,以及分词不丢字符。

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::base::test_support::find;
use gpui_kit::{
    self as gpui, AnyElement, App, Context, IntoElement as _, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div()
            .size_full()
            .p(px(20.))
            .child(div().w(px(480.)).child((self.0)(window, cx)))
    }
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    cx.update(zerx_ui_gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    cx.run_until_parked();
    cx
}

#[gpui::test]
fn copy_button_writes_the_whole_source(cx: &mut TestAppContext) {
    let copies = Rc::new(Cell::new(0));
    let count = copies.clone();
    let cx = open(cx, move |_, _| {
        let count = count.clone();
        CodeBlock::new("code", "let a = 1;\nlet b = 2;")
            .language("ts")
            .line_numbers(true)
            .max_height(px(40.))
            .on_copy(move |_, _| count.set(count.get() + 1))
            .into_any_element()
    });
    assert!(cx.debug_bounds("zx-code-number-2").is_some());

    let at = cx.update(|window, _| {
        find(window, &[], &"zx-code-copy".into())
            .expect("复制按钮应当在画面上")
            .bounds()
            .center()
    });
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()),
        Some("let a = 1;\nlet b = 2;".to_owned())
    );
    assert_eq!(copies.get(), 1);
}

#[test]
fn highlighting_keeps_every_character() {
    let samples = [
        ("ts", "const a = `x ${b} y`; // tail\n/* open"),
        ("bash", "echo \"$HOME\" # c\n'unterminated"),
        ("html", "<!-- a -->\n<a href=\"x\">é &amp; 中</a"),
        ("python", "def f():\n\n    return '''\ndoc\n'''\n"),
        ("rust", "let s = \"multi\nline\";\n"),
        ("css", ".a { b: 1px }"),
        ("json", "{\"k\": [1.5e3, true, null]}"),
        ("unknown", "plain text"),
    ];
    for (language, source) in samples {
        let lines = token_lines(source, &tokenize(source, Some(language)));
        let joined = lines
            .iter()
            .map(|(_, tokens)| {
                tokens
                    .iter()
                    .map(|token| &source[token.range.clone()])
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(joined, source, "{language}");
    }
}
