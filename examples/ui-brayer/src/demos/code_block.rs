use brayer::ui::{Document, NodeId, Tag};
use serde_json::Value;
use zerx_ui_brayer::CodeBlock;

use super::Component;

pub const COMPONENT: Component = Component {
	name:  "code-block",
	demos: &[
		("basic", basic),
		("highlighted", highlighted),
		("output", output),
		("playground", playground),
	],
};

const GREETING: &str = "export function Greeting({ name }: { name: string }) {
  return <p className=\"greeting\">Hello, {name}!</p>;
}";

const COUNTER: &str = "const [count, setCount] = useState(0);
return <Button onClick={() => setCount(count + 1)}>{count}</Button>;";

const TOTAL: &str = "fn total(items: &[u32]) -> u32 {
    // Sum without overflow checks.
    items.iter().copied().sum()
}";

const COMMIT: &str = "git switch -c fix/tokens
bun run check && git commit -m \"fix: tokens for $USER\" # done";

const LOG: &str = "$ bun run build
[1/4] Reading tokens from tokens/tokens.json
[2/4] Writing packages/ui-core/src/tokens.css and packages/ui-core/src/tokens.ts
[3/4] Compiling 312 icons in four styles
warning: icons/sparkles/filled.svg has a node outside the 24 grid and was snapped to the nearest whole unit
[4/4] Bundling packages
  core      48.2 kB
  react     21.7 kB
Done in 3.4s";

fn column(doc: &mut Document, parent: NodeId) -> NodeId {
	let node = doc.create(Tag::Div);
	doc.set_style(
		node,
		"display: flex; flex-direction: column; gap: 12px; width: 100%; max-width: 480px",
	);
	doc.append(parent, node);
	node
}

fn basic(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent);
	CodeBlock::new(GREETING).language("tsx").mount(doc, area);
	CodeBlock::new(GREETING)
		.language("tsx")
		.title("greeting.tsx")
		.line_numbers(true)
		.mount(doc, area);
}

fn highlighted(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent);
	for (code, language) in [(COUNTER, "tsx"), (TOTAL, "rust"), (COMMIT, "bash")] {
		CodeBlock::new(code).language(language).mount(doc, area);
	}
}

fn output(doc: &mut Document, parent: NodeId, _props: &Value) {
	let area = column(doc, parent);
	CodeBlock::new(LOG)
		.wrap(true)
		.max_height(160.0)
		.hide_header(true)
		.mount(doc, area);
}

fn sample(language: &str) -> &'static str {
	match language {
		"ts" => "export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value)); // inclusive
}",
		"json" => "{
  \"name\": \"@zerx-ui/core\",
  \"private\": false,
  \"version\": 1
}",
		"bash" => "for file in src/*.ts; do
  echo \"checking $file\" # one at a time
done",
		"css" => ".button:hover {
  color: var(--zx-foreground);
  padding: 8px 12px;
}",
		"html" => "<!DOCTYPE html>
<a href=\"/docs\" class=\"link\">Read the docs &amp; examples</a>",
		"rust" => "fn main() {
    let names = vec![\"Ada\", \"Grace\"];
    println!(\"{names:?}\");
}",
		"python" => "def greet(name: str) -> str:
    return f\"Hello, {name}!\"  # f-string",
		_ => "export function Greeting({ name }: { name: string }) {
  return <p className=\"greeting\">Hello, {name}! You have new messages waiting in your inbox.</p>;
}",
	}
}

fn playground(doc: &mut Document, parent: NodeId, props: &Value) {
	let text = |name: &str| props.get(name).and_then(Value::as_str);
	let flag = |name: &str, default: bool| props.get(name).and_then(Value::as_bool).unwrap_or(default);
	let language = text("language").unwrap_or("tsx");
	let area = column(doc, parent);
	let mut block = CodeBlock::new(sample(language))
		.language(language)
		.title(text("title").unwrap_or(""))
		.highlight(flag("highlight", true))
		.line_numbers(flag("lineNumbers", false))
		.wrap(flag("wrap", false))
		.hide_header(flag("hideHeader", false));
	let height = props.get("maxHeight").and_then(Value::as_f64).unwrap_or(240.0);
	if height > 0.0 {
		block = block.max_height(height as f32);
	}
	block.mount(doc, area);
}
