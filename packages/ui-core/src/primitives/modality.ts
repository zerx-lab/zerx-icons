/**
 * 最近一次离散输入来自键盘还是指针。脚本调用 `focus()` 时浏览器的
 * `:focus-visible` 判断靠不住,弹层里的焦点环与高亮以这里为准。
 */
export type Modality = "keyboard" | "pointer";

let last: Modality = "pointer";
let installed = false;

const modifiers: Record<string, true> = { Shift: true, Control: true, Alt: true, Meta: true, CapsLock: true };

export function trackModality(): void {
  if (installed || typeof document === "undefined") return;
  installed = true;
  document.addEventListener(
    "keydown",
    (event) => {
      if (!modifiers[event.key]) last = "keyboard";
    },
    true,
  );
  document.addEventListener("pointerdown", () => (last = "pointer"), true);
}

export function lastInput(): Modality {
  return last;
}
