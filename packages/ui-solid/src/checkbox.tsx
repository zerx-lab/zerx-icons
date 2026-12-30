import { cx } from "@zerx-ui/core/attrs";
import {
  checkboxAttrs,
  checkboxBehavior,
  checkboxCheckPath,
  checkboxDashPath,
  checkboxInputAttrs,
  type CheckboxSize,
} from "@zerx-ui/core/checkbox";
import { Show, splitProps, type JSX } from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/checkbox.css";

export type { CheckboxSize };

export type CheckboxProps = Omit<
  JSX.ButtonHTMLAttributes<HTMLButtonElement>,
  "type" | "value" | "name" | "onChange" | "children"
> & {
  checked?: boolean;
  defaultChecked?: boolean;
  indeterminate?: boolean;
  onCheckedChange?: (checked: boolean) => void;
  invalid?: boolean;
  size?: CheckboxSize;
  name?: string;
  /** 默认 `on`。 */
  value?: string;
  required?: boolean;
  ariaLabel?: string;
};

/** 方框里的勾与横线,CheckboxItem 的方框用同一份。 */
export function CheckboxMark(): JSX.Element {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path data-part="check" d={checkboxCheckPath} pathLength="1" />
      <path data-part="dash" d={checkboxDashPath} pathLength="1" />
    </svg>
  );
}

export function Checkbox(props: CheckboxProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "checked",
    "defaultChecked",
    "indeterminate",
    "onCheckedChange",
    "disabled",
    "invalid",
    "size",
    "id",
    "name",
    "value",
    "required",
    "ariaLabel",
    "class",
    "ref",
  ]);
  const [checked, setChecked] = createControllable(
    () => local.checked,
    local.defaultChecked ?? false,
    (next) => local.onCheckedChange?.(next),
  );
  const hasInput = () => local.name !== undefined || Boolean(local.required);
  const behavior = createBehavior(checkboxBehavior, () => {
    // 行为不读它,但隐藏 input 出现时要让行为把 `checked` 同步过去。
    hasInput();
    return {
      checked: checked(),
      indeterminate: local.indeterminate,
      disabled: local.disabled,
      onCheckedChange: (next: boolean) => {
        // 半选时点击要报告 true,即使内部值本来就是 true。
        if (next === checked()) local.onCheckedChange?.(next);
        else setChecked(next);
      },
    };
  });
  const button = (
    <button
      {...rest}
      {...domAttrs(
        checkboxAttrs({
          checked: checked(),
          indeterminate: local.indeterminate,
          disabled: local.disabled,
          invalid: local.invalid,
          size: local.size,
          id: local.id,
          ariaLabel: local.ariaLabel,
        }),
      )}
      type="button"
      class={cx("zx-checkbox", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <CheckboxMark />
    </button>
  );

  // 没有表单字段时只返回按钮本身:Tooltip 这类部件要能直接挂到它上面。
  return (
    <Show when={hasInput()} fallback={button}>
      {[
        button,
        <input
          type="checkbox"
          {...domAttrs(checkboxInputAttrs())}
          name={local.name}
          value={local.value ?? "on"}
          required={local.required}
          disabled={local.disabled}
        />,
      ]}
    </Show>
  );
}
