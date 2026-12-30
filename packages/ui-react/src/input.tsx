import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input.css";
import { cx } from "@zerx-ui/core/attrs";
import { file as fileGlyph, minus, plus } from "@zerx-ui/core/glyphs";
import {
  inputAttrs,
  inputFileBehavior,
  inputIconAttrs,
  inputNumberBehavior,
  inputStepAttrs,
  inputStepsAttrs,
  inputWrapperAttrs,
  type InputSize,
} from "@zerx-ui/core/input";
import type { InputHTMLAttributes, ReactNode, Ref } from "react";
import { reactProps, useBehavior } from "./adapter.ts";
import { Icon } from "./icon.tsx";

export type { InputSize } from "@zerx-ui/core/input";

const NONE = {};

export interface InputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "size" | "value" | "defaultValue" | "children"> {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: InputSize;
  invalid?: boolean;
  ariaLabel?: string;
  onFilesChange?: (files: File[]) => void;
  ref?: Ref<HTMLInputElement>;
}

export function Input({
  type = "text",
  size,
  invalid,
  value,
  defaultValue,
  onValueChange,
  onChange,
  onFilesChange,
  ariaLabel,
  className,
  disabled,
  readOnly,
  ...rest
}: InputProps): ReactNode {
  const options = { type, size, invalid };
  const attrs = reactProps(inputAttrs(options));
  const wrapper = inputWrapperAttrs(options);
  const [fileRef] = useBehavior(inputFileBehavior, { onFilesChange });
  const [numberRef] = useBehavior(inputNumberBehavior, NONE);
  const file = type === "file";

  const input = (
    <input
      {...rest}
      {...attrs}
      className={cx(attrs.className, className)}
      type={type}
      disabled={disabled}
      readOnly={readOnly}
      aria-label={ariaLabel ?? rest["aria-label"]}
      value={file ? undefined : value}
      defaultValue={file || value !== undefined ? undefined : defaultValue}
      onChange={(event) => {
        onChange?.(event);
        if (!file) onValueChange?.(event.currentTarget.value);
      }}
    />
  );

  if (!wrapper) return input;
  const locked = Boolean(disabled || readOnly);
  return (
    // 按类型换一个节点:外层的行为跟着重建。
    <div key={type} {...reactProps(wrapper)} ref={file ? fileRef : numberRef}>
      {file && <Icon glyph={fileGlyph} {...reactProps(inputIconAttrs())} />}
      {input}
      {!file && (
        <span {...reactProps(inputStepsAttrs())}>
          <button {...reactProps(inputStepAttrs(-1))} disabled={locked}>
            <Icon glyph={minus} />
          </button>
          <button {...reactProps(inputStepAttrs(1))} disabled={locked}>
            <Icon glyph={plus} />
          </button>
        </span>
      )}
    </div>
  );
}
