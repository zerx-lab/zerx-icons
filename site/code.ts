// 可复制的代码块,以及按框架切换的代码块。
import { FRAMEWORKS, type Framework } from "./frameworks.ts";
import type { MessageKey } from "./i18n.ts";
import { caption, create, radio, recall, remember, text } from "./shared.ts";

/** 复制后按钮文字短暂变成结果,并让读屏念出来。朗读区放在按钮外:按钮的子节点不会被可靠地播报。 */
export function copyWith(button: HTMLElement, content: () => string | undefined) {
  const label = button.dataset["i18n"] as MessageKey;
  const status = create("span", "sr-only");
  status.role = "status";
  button.after(status);
  let timer = 0;
  button.addEventListener("click", async () => {
    const value = content();
    if (!value) return;
    let outcome: MessageKey = "copied";
    try {
      await navigator.clipboard.writeText(value);
    } catch {
      outcome = "copyFailed";
    }
    window.clearTimeout(timer);
    button.textContent = status.textContent = text(outcome);
    timer = window.setTimeout(() => {
      button.textContent = text(label);
      status.textContent = "";
    }, 1600);
  });
}

const TOKENS = /(?<string>"[^"]*"|`[^`]*`)|(?<keyword>\b(?:import|export|from|use|const|let|script|template|setup)\b)|(?<number>\b0x[\da-f]+\b|\b\d+(?:\.\d+)?\b)|(?<name>\b[A-Z]\w*\b)/g;

/** 四种语言共用一条规则,只分字符串、关键字、数字与类型名;文本内容不变,复制不受影响。 */
function highlight(target: HTMLElement, code: string) {
  const nodes: (string | HTMLElement)[] = [];
  let end = 0;
  for (const match of code.matchAll(TOKENS)) {
    const [kind] = Object.entries(match.groups ?? {}).find(([, value]) => value !== undefined) ?? [];
    nodes.push(code.slice(end, match.index), create("span", `token-${kind}`, match[0]));
    end = match.index + match[0].length;
  }
  target.replaceChildren(...nodes, code.slice(end));
}

export function codeBlock(code = "") {
  const content = create("code");
  highlight(content, code);
  const scroller = create("pre", "", content);
  // 代码会横向滚动,键盘用户也要能滚。
  scroller.tabIndex = 0;
  scroller.translate = false;
  const copy = create("button", "text-button", text("copy"));
  copy.type = "button";
  copy.dataset["i18n"] = "copy";
  const node = create("div", "code", scroller, copy);
  copyWith(copy, () => content.textContent);
  return { node, content };
}

let groups = 0;
/** 框架单选加代码块;选过的框架各页通用,`code` 返回 undefined 的框架不列出。返回的函数用来在图标变化后重画。 */
export function frameworkCode(container: HTMLElement, code: (framework: Framework) => string | undefined): () => void {
  const saved = recall("framework");
  const available = FRAMEWORKS.filter((framework) => code(framework) !== undefined);
  let current = available.find(({ id }) => id === saved) ?? FRAMEWORKS[0];
  const { node, content } = codeBlock();
  const render = () => {
    highlight(content, code(current) ?? "");
  };
  const group = `framework-${groups++}`;
  const choices = create("fieldset", "choices frameworks", create("legend", "sr-only", caption("framework")));
  for (const framework of available) {
    const name = create("span", "", framework.name);
    name.translate = false;
    const choice = radio(group, framework.id, () => {
      current = framework;
      remember("framework", framework.id);
      choice.scrollIntoView({ block: "nearest", inline: "nearest" });
      render();
    }, name);
    choice.querySelector("input")?.toggleAttribute("checked", framework === current);
    choices.append(choice);
  }
  container.append(choices, node);
  render();
  return render;
}
