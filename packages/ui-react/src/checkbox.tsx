import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/checkbox.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  checkboxAttrs,
  checkboxBehavior,
  checkboxCheckPath,
  checkboxDashPath,
  checkboxInputAttrs,
  type CheckboxSize,
} from "@zerx-ui/core/checkbox";
import type { ButtonHTMLAttributes, ReactNode, Ref } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";

export type { CheckboxSize } from "@zerx-ui/core/checkbox";

export interface CheckboxProps
  extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, "type" | "value" | "name" | "onChange" | "children"> {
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
  ref?: Ref<HTMLButtonElement>;
}

/** 方框里的勾与横线,CheckboxItem 的方框用同一份。 */
export function CheckboxMark(): ReactNode {
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path data-part="check" d={checkboxCheckPath} pathLength={1} />
      <path data-part="dash" d={checkboxDashPath} pathLength={1} />
    </svg>
  );
}

export function Checkbox({
  checked,
  defaultChecked = false,
  indeterminate,
  onCheckedChange,
  disabled,
  invalid,
  size,
  id,
  name,
  value = "on",
  required,
  ariaLabel,
  className,
  ref,
  ...props
}: CheckboxProps): ReactNode {
  const [state, setChecked] = useControllable(checked, defaultChecked, onCheckedChange);
  const [behaviorRef] = useBehavior(checkboxBehavior, {
    checked: state,
    indeterminate,
    disabled,
    onCheckedChange: (next) => {
      // 半选时点击要报告 true,即使内部值本来就是 true。
      if (next === state) onCheckedChange?.(next);
      else setChecked(next);
    },
  });
  const rootRef = useMergedRefs<HTMLButtonElement>(behaviorRef, ref);
  const attrs = reactProps(
    checkboxAttrs({ checked: state, indeterminate, disabled, invalid, size, id, ariaLabel }),
  );

  return (
    <>
      <button {...props} {...attrs} type="button" className={cx(attrs.className, className)} ref={rootRef}>
        <CheckboxMark />
      </button>
      {(name !== undefined || required) && (
        <input
          type="checkbox"
          {...reactProps(checkboxInputAttrs())}
          name={name}
          value={value}
          required={required}
          disabled={disabled}
        />
      )}
    </>
  );
}
