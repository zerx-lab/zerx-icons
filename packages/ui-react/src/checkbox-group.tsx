import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/checkbox-group.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  checkboxBoxAttrs,
  checkboxGroupAttrs,
  checkboxGroupBehavior,
  checkboxItemAttrs,
} from "@zerx-ui/core/checkbox-group";
import { createContext, useContext, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { CheckboxMark, type CheckboxSize } from "./checkbox.tsx";

const CheckboxGroupContext = createContext<readonly string[]>([]);

export interface CheckboxGroupProps extends Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onChange"> {
  value?: string[];
  defaultValue?: string[];
  onValueChange?: (value: string[]) => void;
  size?: CheckboxSize;
  ariaLabel?: string;
  ref?: Ref<HTMLDivElement>;
}

export function CheckboxGroup({
  value,
  defaultValue = [],
  onValueChange,
  size,
  ariaLabel,
  className,
  children,
  ref,
  ...props
}: CheckboxGroupProps): ReactNode {
  const [selected, setSelected] = useControllable(value, defaultValue, onValueChange);
  const [behaviorRef] = useBehavior(checkboxGroupBehavior, { value: selected, onValueChange: setSelected });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(checkboxGroupAttrs({ size, ariaLabel }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="merge-layer" aria-hidden="true" />
      <div data-part="highlight" aria-hidden="true" />
      <CheckboxGroupContext value={selected}>{children}</CheckboxGroupContext>
      <div data-part="focus-ring" aria-hidden="true" />
    </div>
  );
}

export interface CheckboxItemProps extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
  value: string;
  label: string;
  ref?: Ref<HTMLDivElement>;
}

export function CheckboxItem({ value, label, className, ...props }: CheckboxItemProps): ReactNode {
  const checked = useContext(CheckboxGroupContext).includes(value);
  const attrs = reactProps(checkboxItemAttrs({ value, label, checked }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)}>
      <span {...reactProps(checkboxBoxAttrs(checked))}>
        <CheckboxMark />
      </span>
      <span data-part="text">
        <span aria-hidden="true">{label}</span>
        <span>{label}</span>
      </span>
    </div>
  );
}
