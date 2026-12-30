// 页面搜索(⌘K / Ctrl K)。条目直接取自左栏的链接,不另建索引。
import { create, element } from "../shared.ts";
import { glide, lightDismiss, step } from "./ui.ts";

export function search() {
  const dialog = element<HTMLDialogElement>("search");
  const input = element<HTMLInputElement>("search-input");
  const list = element("search-results");
  const empty = element("search-empty");
  const entries = [...document.querySelectorAll<HTMLAnchorElement>("#rail-body a[data-search]")].map((source, index) => {
    const link = create("a", "", ...[...source.childNodes].map((node) => node.cloneNode(true)));
    link.href = source.href;
    link.tabIndex = -1;
    const option = create("li", "", link);
    option.id = `result-${index}`;
    option.role = "option";
    return { option, link, keywords: source.dataset["search"] ?? "" };
  });
  list.append(...entries.map(({ option }) => option));
  // 这里的 aria-selected 就是当前高亮项,不能按“选中项不参与悬停”处理。
  const highlight = glide(list, '[role="option"]', { isSelected: () => false });
  let results = entries;
  let active = 0;

  function select(next: number) {
    active = next;
    for (const { option } of entries) option.ariaSelected = "false";
    const option = results[active]?.option;
    if (option) {
      option.ariaSelected = "true";
      option.scrollIntoView({ block: "nearest" });
      input.setAttribute("aria-activedescendant", option.id);
    } else input.removeAttribute("aria-activedescendant");
    highlight.setActive(option ?? null);
  }
  function filter() {
    const words = input.value.toLowerCase().split(/\s+/).filter(Boolean);
    results = entries.filter(({ keywords }) => words.every((word) => keywords.includes(word)));
    for (const entry of entries) entry.option.hidden = !results.includes(entry);
    empty.hidden = results.length > 0;
    select(0);
  }
  function open() {
    if (dialog.open) return;
    input.value = "";
    dialog.showModal();
    filter();
    list.scrollTop = 0;
  }

  input.addEventListener("input", filter);
  input.addEventListener("keydown", (event) => {
    // 输入法组词时的回车与方向键归输入法。
    if (event.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      results[active]?.link.click();
      return;
    }
    // Home、End 留给输入框里的光标。
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    const next = step(event.key, active, results.length);
    event.preventDefault();
    if (next !== undefined && results.length > 0) select(next);
  });
  list.addEventListener("pointermove", (event) => {
    const option = (event.target as Element).closest('[role="option"]');
    const index = results.findIndex((entry) => entry.option === option);
    if (index >= 0 && index !== active) select(index);
  });
  // 高亮跟着键盘与指针停在当前项上,指针离开列表时不熄灭。
  list.addEventListener("pointerleave", () => highlight.setActive(results[active]?.option ?? null));
  lightDismiss(dialog);
  return { open, toggle: () => (dialog.open ? dialog.close() : open()) };
}
