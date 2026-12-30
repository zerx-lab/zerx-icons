// 示例源码:页面上展示的就是示例应用实际编译的代码,构建时读取并高亮。
import { join } from "node:path";
import { ROOT } from "../../compiler/ir.ts";
import { escape } from "./html.ts";
import { TARGETS, type Target } from "./options.ts";

const snake = (name: string) => name.replaceAll("-", "_");

/** 原生示例一个文件装多个函数:取出 `use` 语句与 id 对应的那个函数。依赖 rustfmt 的排版:顶层函数以行首的 `}` 结束。 */
export function rustDemo(source: string, id: string): string | undefined {
  const lines = source.split("\n");
  // 示例 id 是 Rust 关键字时,函数名写成 `r#static`。
  const signature = new RegExp(`^(?:pub(?:\\([a-z]+\\))?\\s+)?fn (?:r#)?${snake(id)}\\b`);
  const start = lines.findIndex((line) => signature.test(line));
  if (start < 0) return;
  let head = start;
  while (head > 0 && /^(?:#\[|\/\/)/.test(lines[head - 1] ?? "")) head--;
  const end = lines[start]?.endsWith("}") ? start : lines.indexOf("}", start);
  const imports: string[] = [];
  let open = false;
  for (const line of lines) {
    if (!open && !line.startsWith("use ")) continue;
    imports.push(line);
    open = !line.trimEnd().endsWith(";");
  }
  const body = lines.slice(head, end + 1).join("\n");
  return imports.length > 0 ? `${imports.join("\n")}\n\n${body}` : body;
}

async function read(path: string): Promise<string | undefined> {
  const file = Bun.file(path);
  return (await file.exists()) ? file.text() : undefined;
}

/** 原生目标的示例要登记才会编译进去,没做完的组件只有文件、没有登记。Web 目标由 `import.meta.glob` 收集,不用登记。 */
async function registered(target: Target, component: string, directory: string): Promise<boolean> {
  if (target === "nsh") return ((await read(join(directory, "index.ts"))) ?? "").includes(`component: "${component}"`);
  if (target === "gpui" || target === "brayer") return new RegExp(`\\b${snake(component)}::COMPONENT\\b`).test((await read(join(directory, "mod.rs"))) ?? "");
  return true;
}

/** 某个目标下各示例的源码;缺的示例不在结果里。 */
async function demoSources(target: Target, component: string, demos: string[]): Promise<Map<string, string>> {
  const directory = join(ROOT, "examples", `ui-${target}`, "src", "demos");
  const found = new Map<string, string>();
  if (!(await registered(target, component, directory))) return found;
  // gpui 与 Brayer 的示例是一个 `.rs` 文件里的多个函数,其余目标每个示例一个文件。
  if (target !== "gpui" && target !== "brayer") {
    const files = await Array.fromAsync(new Bun.Glob(`${component}/*.{tsx,jsx,vue,svelte,ts}`).scan({ cwd: directory })).catch(() => []);
    for (const demo of demos) {
      const file = files.find((path) => path.slice(component.length + 1).replace(/\.[^.]+$/, "") === demo);
      if (file) found.set(demo, (await Bun.file(join(directory, file)).text()).trimEnd());
    }
    return found;
  }
  // 模块名不能带连字符,两种写法的文件名都认。
  const source = (await read(join(directory, `${component}.rs`))) ?? (await read(join(directory, `${snake(component)}.rs`)));
  if (source === undefined) return found;
  for (const demo of demos) {
    const code = rustDemo(source, demo);
    if (code !== undefined) found.set(demo, code);
  }
  return found;
}

// 单引号前是 `&`、`<` 时是 Rust 的生命周期,前面是字母时是正文里的撇号,都不当字符串。
const TOKENS =
  /(?<comment>\/\/[^\n]*|\/\*[\s\S]*?\*\/|<!--[\s\S]*?-->)|(?<string>"(?:\\.|[^"\\\n])*"|`(?:\\.|[^`\\])*`|(?<![&<\w])'(?:\\.|[^'\\\n])*')|(?<keyword>\b(?:import|export|from|default|function|return|const|let|if|else|for|use|fn|pub|mut|move|impl|struct|enum|match|script|template|setup)\b)|(?<number>\b0x[\da-fA-F]+\b|\b\d+(?:\.\d+)?\b)|(?<name>\b[A-Z]\w*\b)/g;

export function highlight(code: string): string {
  let html = "";
  let end = 0;
  for (const match of code.matchAll(TOKENS)) {
    const [kind] = Object.entries(match.groups ?? {}).find(([, value]) => value !== undefined) ?? [];
    html += `${escape(code.slice(end, match.index))}<span class="token-${kind}">${escape(match[0])}</span>`;
    end = match.index + match[0].length;
  }
  return html + escape(code.slice(end));
}

/** 每个目标的 `code/<target>.json`(示例 id 到高亮后的 HTML),以及它有没有这个组件。 */
export async function codeFiles(component: string, demos: string[]): Promise<{ target: Target; supported: boolean; body: string }[]> {
  return Promise.all(
    TARGETS.map(async ({ id }) => {
      const sources = await demoSources(id, component, demos);
      return { target: id, supported: sources.size > 0, body: JSON.stringify(Object.fromEntries([...sources].map(([demo, code]) => [demo, highlight(code)]))) };
    }),
  );
}
