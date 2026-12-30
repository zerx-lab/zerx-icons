import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/textarea.css";
import { cx } from "@zerx-ui/core/attrs";
import type { InputSize } from "@zerx-ui/core/input";
import { textareaAttrs } from "@zerx-ui/core/textarea";
import type { ReactNode, Ref, TextareaHTMLAttributes } from "react";
import { reactProps } from "./adapter.ts";

export interface TextareaProps
  extends Omit<TextareaHTMLAttributes<HTMLTextAreaElement>, "value" | "defaultValue" | "children"> {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: InputSize;
  invalid?: boolean;
  ariaLabel?: string;
  ref?: Ref<HTMLTextAreaElement>;
}

export function Textarea({
  size,
  invalid,
  value,
  defaultValue,
  onValueChange,
  onChange,
  ariaLabel,
  className,
  ...rest
}: TextareaProps): ReactNode {
  const attrs = reactProps(textareaAttrs({ size, invalid }));
  return (
    <textarea
      {...rest}
      {...attrs}
      className={cx(attrs.className, className)}
      aria-label={ariaLabel ?? rest["aria-label"]}
      value={value}
      defaultValue={value === undefined ? defaultValue : undefined}
      onChange={(event) => {
        onChange?.(event);
        onValueChange?.(event.currentTarget.value);
      }}
    />
  );
}
