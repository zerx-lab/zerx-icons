import { CodeBlock } from "@zerx-ui/react";

type Language = "tsx" | "ts" | "json" | "bash" | "css" | "html" | "rust" | "python";

interface Props {
  language?: Language;
  title?: string;
  highlight?: boolean;
  lineNumbers?: boolean;
  wrap?: boolean;
  hideHeader?: boolean;
  maxHeight?: number;
}

const samples: Record<Language, string> = {
  tsx: `export function Greeting({ name }: { name: string }) {
  return <p className="greeting">Hello, {name}! You have new messages waiting in your inbox.</p>;
}`,
  ts: `export function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value)); // inclusive
}`,
  json: `{
  "name": "@zerx-ui/core",
  "private": false,
  "version": 1
}`,
  bash: `for file in src/*.ts; do
  echo "checking $file" # one at a time
done`,
  css: `.button:hover {
  color: var(--zx-foreground);
  padding: 8px 12px;
}`,
  html: `<!DOCTYPE html>
<a href="/docs" class="link">Read the docs &amp; examples</a>`,
  rust: `fn main() {
    let names = vec!["Ada", "Grace"];
    println!("{names:?}");
}`,
  python: `def greet(name: str) -> str:
    return f"Hello, {name}!"  # f-string`,
};

export default function Playground({
  language = "tsx",
  title = "",
  highlight = true,
  lineNumbers = false,
  wrap = false,
  hideHeader = false,
  maxHeight = 240,
}: Props) {
  return (
    <div style={{ width: "100%", maxWidth: 480 }}>
      <CodeBlock
        code={samples[language]}
        language={language}
        title={title || undefined}
        highlight={highlight}
        lineNumbers={lineNumbers}
        wrap={wrap}
        hideHeader={hideHeader}
        maxHeight={maxHeight > 0 ? maxHeight : undefined}
      />
    </div>
  );
}
