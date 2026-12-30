//! `components/code-block/craft.md` 的行为与分词用例。

mod field_stage;

use std::{cell::Cell, rc::Rc};

use brayer::ui::{Key, NodeId};
use field_stage::App;
use zerx_ui_brayer::{CodeBlock, code_block, code_tokenizer::tokenize};

fn tokens<'a>(code: &'a str, language: &str) -> Vec<(&'static str, &'a str)> {
	tokenize(code, Some(language))
		.into_iter()
		.map(|token| (token.kind.as_str(), &code[token.range]))
		.collect()
}

#[test]
fn tokenizer_vectors() {
	assert_eq!(tokens("const a = fn(1) // x", "ts"), [
		("keyword", "const"),
		("plain", " a = "),
		("function", "fn"),
		("plain", "("),
		("number", "1"),
		("plain", ") "),
		("comment", "// x"),
	]);
	assert_eq!(tokens("{\"a\": true}", "json"), [
		("plain", "{"),
		("property", "\"a\""),
		("plain", ": "),
		("constant", "true"),
		("plain", "}"),
	]);
	assert_eq!(tokens("git commit -m \"fix $x\" # ok", "bash"), [
		("function", "git"),
		("plain", " commit "),
		("constant", "-m"),
		("plain", " "),
		("string", "\"fix "),
		("variable", "$x"),
		("string", "\""),
		("plain", " "),
		("comment", "# ok"),
	]);
	assert_eq!(tokens(".a { color: var(--x); }", "css"), [
		("attribute", ".a"),
		("plain", " { "),
		("property", "color"),
		("plain", ": "),
		("function", "var"),
		("plain", "("),
		("variable", "--x"),
		("plain", "); }"),
	]);
	assert_eq!(tokens("<a href=\"/\">x</a>", "html"), [
		("plain", "<"),
		("tag", "a"),
		("plain", " "),
		("attribute", "href"),
		("plain", "="),
		("string", "\"/\""),
		("plain", ">x</"),
		("tag", "a"),
		("plain", ">"),
	]);
	assert_eq!(tokens("let v = vec![1u8];", "rust"), [
		("keyword", "let"),
		("plain", " v = "),
		("function", "vec!"),
		("plain", "["),
		("number", "1u8"),
		("plain", "];"),
	]);
	assert_eq!(tokens("def f(x): return None", "python"), [
		("keyword", "def"),
		("plain", " "),
		("function", "f"),
		("plain", "(x): "),
		("keyword", "return"),
		("plain", " "),
		("constant", "None"),
	]);
}

#[test]
fn tokenizer_keeps_every_byte_of_unfinished_and_nested_input() {
	let cases = [
		("tsx", "return <Card title=\"a\">{items.map((x) => <i key={x}>{x}</i>)} 文字</Card>"),
		("ts", "const s = `a ${b({ c: `${d}` })} e"),
		("ts", "/* 没有结束\n'x"),
		("rust", "r#\"raw \"# /* a /* b */ c */ 'a: 'x' \"未闭合"),
		("python", "f\"{a['b']!r:>{w}}\" '''\n三引号"),
		("html", "<!-- x --><script>let a = 1</script><style>a{}</style>&amp;<br"),
		("bash", "echo \"$(ls -la \"$HOME\")\" '无结束"),
		("css", "@media (x) { a:hover { width: 1.5em !important } }"),
		("json", "// c\n[-1.5e+3, \"é"),
	];
	for (language, code) in cases {
		let joined: String = tokens(code, language).iter().map(|&(_, text)| text).collect();
		assert_eq!(joined, code, "{language}");
	}
}

#[test]
fn unknown_language_is_plain_and_aliases_ignore_case() {
	assert_eq!(tokens("const a", "cobol"), [("plain", "const a")]);
	assert_eq!(tokens("const a", "JavaScript")[0], ("keyword", "const"));
}

const CODE: &str = "const a = 1;\n\nconst b = 2;\n";

fn mount(app: &mut App, block: CodeBlock) -> (NodeId, NodeId) {
	let host = app.host();
	let root = block.mount(&mut app.doc, host);
	app.settle();
	let button = app.one(root, "button");
	(root, button)
}

fn status(app: &App, root: NodeId) -> String {
	app.doc.text_content(app.one(root, "[role='status']"))
}

#[test]
fn copies_the_raw_code_and_announces_it_for_two_seconds() {
	let mut app = App::new();
	let count = Rc::new(Cell::new(0));
	let hits = count.clone();
	let (root, button) = mount(
		&mut app,
		CodeBlock::new(CODE)
			.language("ts")
			.line_numbers(true)
			.on_copy(move |_| hits.set(hits.get() + 1)),
	);
	assert_eq!(app.attr(button, "aria-label").as_deref(), Some("Copy code"));

	app.click(button);
	// 带着末尾换行,与高亮和行号无关。
	assert_eq!(app.doc.copied(), Some(CODE));
	assert_eq!(status(&app, root), "Copied");

	// 窗口内再复制一次,重新计时。
	app.run(1500.0);
	app.click(button);
	app.run(1500.0);
	assert_eq!(status(&app, root), "Copied");
	app.run(600.0);
	assert_eq!(status(&app, root), "");
	assert_eq!(count.get(), 2);
}

#[test]
fn keyboard_copies() {
	let mut app = App::new();
	let (_, button) = mount(&mut app, CodeBlock::new("ls").hide_header(true));
	app.doc.focus(button);
	app.key(Key::Enter);
	assert_eq!(app.doc.copied(), Some("ls"));
}

#[test]
fn line_numbers_drop_one_trailing_newline_and_keep_empty_lines() {
	let mut app = App::new();
	let (root, _) = mount(&mut app, CodeBlock::new(CODE).language("ts").line_numbers(true));
	let numbers: Vec<String> = app
		.all(root, "[data-part='number']")
		.iter()
		.map(|&node| app.doc.text_content(node))
		.collect();
	assert_eq!(numbers, ["1", "2", "3"]);
	let lines = app.all(root, "[data-part='line']");
	let (full, empty) = (app.height(lines[0]), app.height(lines[1]));
	assert!(empty > 0.0 && (full - empty).abs() < 1.0);
}

#[test]
fn title_replaces_the_language_and_set_code_redraws() {
	let mut app = App::new();
	let (root, button) =
		mount(&mut app, CodeBlock::new("a").language("ts").title("greeting.tsx"));
	assert_eq!(app.doc.text_content(app.one(root, "[data-part='title']")), "greeting.tsx");

	code_block::set_code(&mut app.doc, root, "const b");
	app.settle();
	assert_eq!(app.doc.text_content(app.one(root, "code")), "const b");
	app.click(button);
	assert_eq!(app.doc.copied(), Some("const b"));
}

#[test]
fn capped_body_scrolls_from_the_keyboard() {
	let mut app = App::new();
	let code = "line\n".repeat(30);
	let (root, _) = mount(&mut app, CodeBlock::new(code).max_height(80.0));
	let body = app.one(root, "[data-part='body']");
	assert!(app.height(body) <= 81.0);
	app.doc.focus(body);
	app.key(Key::Down);
	assert!(app.doc.node(body).scroll.y > 0.0);
	app.key(Key::End);
	assert_eq!(app.doc.node(body).scroll.y, app.doc.max_scroll(body).y);
	app.key(Key::Home);
	assert_eq!(app.doc.node(body).scroll.y, 0.0);
}
