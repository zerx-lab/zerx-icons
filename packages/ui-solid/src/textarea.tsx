import { cx } from "@zerx-ui/core/attrs";
import type { InputSize } from "@zerx-ui/core/input";
import { textareaAttrs } from "@zerx-ui/core/textarea";
import { onMount, splitProps, type JSX } from "solid-js";
import { callHandler, createTextValue, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/textarea.css";

export type TextareaProps = Omit<JSX.TextareaHTMLAttributes<HTMLTextAreaElement>, "value" | "children"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: InputSize;
  invalid?: boolean;
  ariaLabel?: string;
  autoFocus?: boolean;
};

export function Textarea(props: TextareaProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "size",
    "invalid",
    "value",
    "defaultValue",
    "onValueChange",
    "onInput",
    "ariaLabel",
    "autoFocus",
    "class",
    "ref",
  ]);
  const text = createTextValue(
    () => local.value,
    local.defaultValue,
    (next) => local.onValueChange?.(next),
  );
  let element!: HTMLTextAreaElement;
  onMount(() => {
    if (local.autoFocus) element.focus();
  });
  return (
    <textarea
      {...rest}
      {...domAttrs(textareaAttrs({ size: local.size, invalid: local.invalid }))}
      class={cx("zx-textarea", local.class)}
      aria-label={local.ariaLabel}
      onInput={(event) => {
        callHandler(local.onInput, event);
        text.input(event.currentTarget.value);
      }}
      ref={mergeRefs((node: HTMLTextAreaElement) => {
        element = node;
        text.ref(node);
      }, local.ref)}
    >
      {text.initial}
    </textarea>
  );
}
