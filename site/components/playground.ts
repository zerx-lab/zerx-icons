// 右栏的试玩控件:取值作为 props 交给 id 为 `playground` 的预览。
import { element } from "../shared.ts";
import type { Control } from "./meta.ts";
import { sentenceCase } from "./options.ts";
import { glide, picker } from "./ui.ts";

export function playground(send: (props: Record<string, unknown>) => void) {
  const data = document.getElementById("playground-data");
  if (!data) return;
  const controls = JSON.parse(data.textContent ?? "[]") as Control[];
  // 下拉里的 `auto` 表示不传这个属性,交给组件的默认值。
  const unset = new Set(controls.filter(({ control }) => control === "select").map(({ prop }) => prop));
  const apply = (props: Record<string, unknown>) => send(Object.fromEntries(Object.entries(props).filter(([prop, next]) => next !== "auto" || !unset.has(prop))));
  const defaults = () => Object.fromEntries(controls.map((control) => [control.prop, control.default as unknown]));
  let props = defaults();
  const list = data.parentElement?.querySelector<HTMLElement>(".control-list");
  if (!list) return;
  /** 当前组合下不起作用的控件置灰禁用。 */
  const gate = () => {
    controls.forEach(({ disabledWhen }, index) => {
      if (!disabledWhen) return;
      const row = list.querySelector<HTMLElement>(`li[data-index="${index}"]`);
      const off = props[disabledWhen.prop] === disabledWhen.equals;
      row?.toggleAttribute("data-disabled", off);
      const field = row?.querySelector<HTMLButtonElement | HTMLInputElement>("button, input");
      if (field) field.disabled = off;
    });
  };
  const set = (prop: string, next: unknown) => {
    props = { ...props, [prop]: next };
    gate();
    apply(props);
  };
  glide(list, "li:not(.glide)");
  const resets = controls.map((control, index) => {
    const row = list.querySelector<HTMLElement>(`li[data-index="${index}"]`);
    switch (control.control) {
      case "switch": {
        const toggle = row?.querySelector<HTMLButtonElement>('[role="switch"]');
        toggle?.addEventListener("click", () => {
          const next = toggle.ariaChecked !== "true";
          toggle.ariaChecked = String(next);
          set(control.prop, next);
        });
        return () => {
          if (toggle) toggle.ariaChecked = String(control.default);
        };
      }
      case "select": {
        const trigger = row?.querySelector<HTMLButtonElement>("button.value");
        const show = (next: string) => {
          const label = trigger?.querySelector("span");
          if (label) label.textContent = sentenceCase(next);
        };
        if (trigger) {
          picker(
            trigger,
            () => row?.querySelector("span")?.innerText ?? control.prop,
            () => control.options.map((option) => ({ value: option, label: sentenceCase(option) })),
            () => String(props[control.prop]),
            (next) => {
              show(next);
              set(control.prop, next);
            },
          );
        }
        return () => show(control.default);
      }
      default: {
        const input = row?.querySelector("input");
        input?.addEventListener("input", () => {
          if (control.control !== "number") set(control.prop, input.value);
          else if (!Number.isNaN(input.valueAsNumber)) set(control.prop, input.valueAsNumber);
        });
        return () => {
          if (input) input.value = String(control.default);
        };
      }
    }
  });
  element("reset").addEventListener("click", () => {
    props = defaults();
    for (const reset of resets) reset();
    gate();
    apply(props);
  });
  gate();
  apply(props);
}
