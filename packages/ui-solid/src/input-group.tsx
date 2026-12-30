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
import { children, createContext, createUniqueId, Show, splitProps, useContext, type JSX } from "solid-js";
import { callHandler, createBehavior, createTextValue, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-group.css";

const NONE = {};
const InputGroupContext = createContext(false);

export type InputGroupProps = JSX.HTMLAttributes<HTMLDivElement> & {
  size?: InputSize;
};

export function InputGroup(props: InputGroupProps): JSX.Element {
  const [local, rest] = splitProps(props, ["size", "class", "ref"]);
  const behavior = createBehavior(inputGroupBehavior, () => NONE);
  return (
    <InputGroupContext.Provider value={true}>
      <div
        {...rest}
        {...domAttrs(inputGroupAttrs({ size: local.size }))}
        class={cx("zx-input-group", local.class)}
        ref={mergeRefs(behavior.ref, local.ref)}
      />
    </InputGroupContext.Provider>
  );
}

/** 多出来的原生属性和 `ref` 落到 input 上,`class` 落在字段外层。 */
export type InputFieldProps = Omit<JSX.InputHTMLAttributes<HTMLInputElement>, "value" | "size" | "children"> & {
  label: string;
  labelHidden?: boolean;
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  icon?: JSX.Element;
  error?: string;
  autoComplete?: JSX.InputHTMLAttributes<HTMLInputElement>["autocomplete"];
};

export function InputField(props: InputFieldProps): JSX.Element {
  if (!useContext(InputGroupContext)) throw new Error("InputField 要放在 InputGroup 里");
  const [local, rest] = splitProps(props, [
    "label",
    "labelHidden",
    "value",
    "defaultValue",
    "onValueChange",
    "onInput",
    "icon",
    "error",
    "disabled",
    "type",
    "id",
    "autoComplete",
    "class",
    "ref",
  ]);
  const generated = createUniqueId();
  const errorId = createUniqueId();
  const inputId = () => local.id ?? generated;
  const invalid = () => Boolean(local.error);
  const icon = children(() => local.icon);
  const text = createTextValue(
    () => local.value,
    local.defaultValue,
    (next) => local.onValueChange?.(next),
  );
  return (
    <div {...domAttrs(inputFieldAttrs({ disabled: local.disabled, invalid: invalid() }))} class={local.class}>
      <label {...domAttrs(inputFieldLabelAttrs({ labelHidden: local.labelHidden }))} for={inputId()}>
        <span {...domAttrs(inputFieldLabelSizerAttrs())}>{local.label}</span>
        <span {...domAttrs(inputFieldLabelTextAttrs())}>{local.label}</span>
      </label>
      <div {...domAttrs(inputFieldControlAttrs())}>
        <Show when={icon()}>
          <span {...domAttrs(inputFieldIconAttrs())}>{icon()}</span>
        </Show>
        <input
          {...rest}
          {...domAttrs(inputFieldInputAttrs({ invalid: invalid(), errorId }))}
          id={inputId()}
          type={local.type ?? "text"}
          disabled={local.disabled}
          autocomplete={local.autoComplete}
          value={text.initial}
          onInput={(event) => {
            callHandler(local.onInput, event);
            text.input(event.currentTarget.value);
          }}
          ref={mergeRefs(text.ref, local.ref)}
        />
      </div>
      <Show when={local.error}>
        <div {...domAttrs(inputFieldErrorAttrs({ id: errorId }))}>
          <Icon glyph={circleAlert} strokeWidth={2} />
          <span>{local.error}</span>
        </div>
      </Show>
    </div>
  );
}
