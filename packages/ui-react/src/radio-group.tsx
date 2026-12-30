import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/radio-group.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  radioGroupAttrs,
  radioGroupBehavior,
  radioInputAttrs,
  radioItemAttrs,
  type RadioGroupSize,
} from "@zerx-ui/core/radio-group";
import { createContext, useContext, useId, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";

export type { RadioGroupSize } from "@zerx-ui/core/radio-group";

interface RadioGroupState {
  value: string | undefined;
  /** 没有表单字段时不渲染原生 radio。 */
  name: string | undefined;
  required: boolean;
}

const RadioGroupContext = createContext<RadioGroupState>({ value: undefined, name: undefined, required: false });

export interface RadioGroupProps extends Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onChange"> {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: RadioGroupSize;
  name?: string;
  required?: boolean;
  ariaLabel?: string;
  ref?: Ref<HTMLDivElement>;
}

export function RadioGroup({
  value,
  defaultValue,
  onValueChange,
  size,
  name,
  required = false,
  ariaLabel,
  className,
  children,
  ref,
  ...props
}: RadioGroupProps): ReactNode {
  const [selected, setSelected] = useControllable<string | undefined>(value, defaultValue, (next) => {
    if (next !== undefined) onValueChange?.(next);
  });
  const id = useId();
  const [behaviorRef] = useBehavior(radioGroupBehavior, { value: selected, onValueChange: setSelected });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(radioGroupAttrs({ size, ariaLabel }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="indicator" aria-hidden="true" />
      <div data-part="highlight" aria-hidden="true" />
      <RadioGroupContext value={{ value: selected, name: name ?? (required ? id : undefined), required }}>
        {children}
      </RadioGroupContext>
      <div data-part="focus-ring" aria-hidden="true" />
    </div>
  );
}

export interface RadioItemProps extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
  value: string;
  label: string;
  ref?: Ref<HTMLDivElement>;
}

export function RadioItem({ value, label, className, ...props }: RadioItemProps): ReactNode {
  const group = useContext(RadioGroupContext);
  const checked = group.value === value;
  const attrs = reactProps(radioItemAttrs({ value, label, checked, tabStop: checked }));

  return (
    <>
      <div {...props} {...attrs} className={cx(attrs.className, className)}>
        <span data-part="circle" aria-hidden="true">
          <span data-part="dot" />
        </span>
        <span data-part="text">
          <span aria-hidden="true">{label}</span>
          <span>{label}</span>
        </span>
      </div>
      {group.name !== undefined && (
        <input
          type="radio"
          {...reactProps(radioInputAttrs())}
          name={group.name}
          value={value}
          required={group.required}
        />
      )}
    </>
  );
}
