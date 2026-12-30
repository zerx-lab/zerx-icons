import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-group.css";
import { cx } from "@zerx-ui/core/attrs";
import { circleAlert } from "@zerx-ui/core/glyphs";
import type { InputSize } from "@zerx-ui/core/input";
import {
  inputFieldAttrs,
  inputFieldControlAttrs,
  inputFieldErrorAttrs,
  inputFieldIconAttrs,
  inputFieldInputAttrs,
  inputFieldLabelAttrs,
  inputFieldLabelSizerAttrs,
  inputFieldLabelTextAttrs,
  inputGroupAttrs,
  inputGroupBehavior,
} from "@zerx-ui/core/input-group";
import { createContext, useContext, useId, type HTMLAttributes, type InputHTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";

const NONE = {};
const InputGroupContext = createContext(false);

export interface InputGroupProps extends HTMLAttributes<HTMLDivElement> {
  size?: InputSize;
  ref?: Ref<HTMLDivElement>;
}

export function InputGroup({ size, className, ref, ...props }: InputGroupProps): ReactNode {
  const attrs = reactProps(inputGroupAttrs({ size }));
  const [groupRef] = useBehavior(inputGroupBehavior, NONE);
  const rootRef = useMergedRefs<HTMLDivElement>(groupRef, ref);
  return (
    <InputGroupContext value={true}>
      <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef} />
    </InputGroupContext>
  );
}

/** 多出来的原生属性和 `ref` 落到 input 上,`className` 落在字段外层。 */
export interface InputFieldProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "defaultValue" | "size" | "children"> {
  label: string;
  labelHidden?: boolean;
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  icon?: ReactNode;
  error?: string;
  ref?: Ref<HTMLInputElement>;
}

export function InputField({
  label,
  labelHidden,
  value,
  defaultValue,
  onValueChange,
  onChange,
  icon,
  error,
  disabled,
  type = "text",
  id,
  className,
  ...rest
}: InputFieldProps): ReactNode {
  if (!useContext(InputGroupContext)) throw new Error("InputField 要放在 InputGroup 里");
  const generated = useId();
  const errorId = useId();
  const inputId = id ?? generated;
  const invalid = Boolean(error);
  return (
    <div {...reactProps(inputFieldAttrs({ disabled, invalid }))} className={className}>
      <label {...reactProps(inputFieldLabelAttrs({ labelHidden }))} htmlFor={inputId}>
        <span {...reactProps(inputFieldLabelSizerAttrs())}>{label}</span>
        <span {...reactProps(inputFieldLabelTextAttrs())}>{label}</span>
      </label>
      <div {...reactProps(inputFieldControlAttrs())}>
        {icon && <span {...reactProps(inputFieldIconAttrs())}>{icon}</span>}
        <input
          {...rest}
          {...reactProps(inputFieldInputAttrs({ invalid, errorId }))}
          id={inputId}
          type={type}
          disabled={disabled}
          value={value}
          defaultValue={value === undefined ? defaultValue : undefined}
          onChange={(event) => {
            onChange?.(event);
            onValueChange?.(event.currentTarget.value);
          }}
        />
      </div>
      {error && (
        <div {...reactProps(inputFieldErrorAttrs({ id: errorId }))}>
          <Icon glyph={circleAlert} strokeWidth={2} />
          <span>{error}</span>
        </div>
      )}
    </div>
  );
}
