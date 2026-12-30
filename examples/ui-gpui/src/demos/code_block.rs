use gpui_kit::{prelude::*, *};
use serde_json::Value;
use zerx_ui_gpui::*;

use super::Component;

pub const COMPONENT: Component = Component {
    name: "code-block",
    demos: &[
        ("basic", basic),
        ("highlighted", highlighted),
        ("output", output),
        ("playground", playground),
    ],
};

fn column() -> Div {
    div().flex().flex_col().gap(px(12.)).w_full().max_w(px(480.))
}

pub fn basic(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const CODE: &str = r#"export function Greeting({ name }: { name: string }) {
  return <p className="greeting">Hello, {name}!</p>;
}"#;
    column()
        .child(CodeBlock::new("plain", CODE).language("tsx"))
        .child(
            CodeBlock::new("titled", CODE)
                .language("tsx")
                .title("greeting.tsx")
                .line_numbers(true),
        )
        .into_any_element()
}

pub fn highlighted(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const TSX: &str = "const [count, setCount] = useState(0);
return <Button onClick={() => setCount(count + 1)}>{count}</Button>;";
    const RUST: &str = "fn total(items: &[u32]) -> u32 {
    // Sum without overflow checks.
    items.iter().copied().sum()
}";
    const BASH: &str = "git switch -c fix/tokens
bun run check && git commit -m \"fix: tokens for $USER\" # done";
    column()
        .child(CodeBlock::new("tsx", TSX).language("tsx"))
        .child(CodeBlock::new("rust", RUST).language("rust"))
        .child(CodeBlock::new("bash", BASH).language("bash"))
        .into_any_element()
}

pub fn output(_: Value, _: &mut Window, _: &mut App) -> AnyElement {
    const LOG: &str = "$ bun run build
[1/4] Reading tokens from tokens/tokens.json
[2/4] Writing packages/ui-core/src/tokens.css and packages/ui-core/src/tokens.ts
[3/4] Compiling 312 icons in four styles
warning: icons/sparkles/filled.svg has a node outside the 24 grid and was snapped to the nearest whole unit
[4/4] Bundling packages
  core      48.2 kB
  react     21.7 kB
Done in 3.4s";
    column()
        .child(
            CodeBlock::new("log", LOG)
                .wrap(true)
                .max_height(px(160.))
                .hide_header(true),
        )
        .into_any_element()
}

fn sample(language: &str) -> &'static str {
    match language {
        "ts" => {
            "export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value)); // inclusive
}"
        }
        "json" => {
            "{
  \"name\": \"@zerx-ui/core\",
  \"private\": false,
  \"version\": 1
}"
        }
        "bash" => {
            "for file in src/*.ts; do
  echo \"checking $file\" # one at a time
done"
        }
        "css" => {
            ".button:hover {
  color: var(--zx-foreground);
  padding: 8px 12px;
}"
        }
        "html" => {
            "<!DOCTYPE html>
<a href=\"/docs\" class=\"link\">Read the docs &amp; examples</a>"
        }
        "rust" => {
            "fn main() {
    let names = vec![\"Ada\", \"Grace\"];
    println!(\"{names:?}\");
}"
        }
        "python" => {
            "def greet(name: str) -> str:
    return f\"Hello, {name}!\"  # f-string"
        }
        _ => {
            "export function Greeting({ name }: { name: string }) {
  return <p className=\"greeting\">Hello, {name}! You have new messages waiting in your inbox.</p>;
}"
        }
    }
}

pub fn playground(props: Value, _: &mut Window, _: &mut App) -> AnyElement {
    let flag = |name: &str, default: bool| props[name].as_bool().unwrap_or(default);
    let language = props["language"].as_str().unwrap_or("tsx");
    let max_height = props["maxHeight"].as_f64().unwrap_or(240.) as f32;
    let mut block = CodeBlock::new("code", sample(language))
        .language(language.to_owned())
        .highlight(flag("highlight", true))
        .line_numbers(flag("lineNumbers", false))
        .wrap(flag("wrap", false))
        .hide_header(flag("hideHeader", false))
        .max_height((max_height > 0.).then(|| px(max_height)));
    if let Some(title) = props["title"].as_str().filter(|title| !title.is_empty()) {
        block = block.title(title.to_owned());
    }
    column().child(block).into_any_element()
}
