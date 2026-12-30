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
  type InputOptions,
  type InputSize,
} from "@zerx-ui/core/input";
import { createMemo, onMount, Show, splitProps, type JSX } from "solid-js";
import { callHandler, createBehavior, createTextValue, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input.css";

export type { InputSize };

const NONE = {};

export type InputProps = Omit<JSX.InputHTMLAttributes<HTMLInputElement>, "size" | "value" | "children"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: InputSize;
  invalid?: boolean;
  ariaLabel?: string;
  autoFocus?: boolean;
  autoComplete?: JSX.InputHTMLAttributes<HTMLInputElement>["autocomplete"];
  onFilesChange?: (files: File[]) => void;
};

export function Input(props: InputProps): JSX.Element {
  // 只有 file 和 number 有外层:换了种类,节点和行为一起重建。
  const kind = createMemo(() => (props.type === "file" || props.type === "number" ? props.type : "plain"));
  return (
    <Show when={kind()} keyed>
      {(current) => {
        if (current === "plain") return <Control {...props} />;
        return current === "file" ? <FileInput {...props} /> : <NumberInput {...props} />;
      }}
    </Show>
  );
}

function options(props: InputProps): InputOptions {
  return { type: props.type ?? "text", size: props.size, invalid: props.invalid };
}

function FileInput(props: InputProps): JSX.Element {
  const behavior = createBehavior(inputFileBehavior, () => ({ onFilesChange: props.onFilesChange }));
  return (
    <div {...domAttrs(inputWrapperAttrs(options(props))!)} ref={behavior.ref}>
      <Icon glyph={fileGlyph} {...domAttrs(inputIconAttrs())} />
      <Control {...props} />
    </div>
  );
}

function NumberInput(props: InputProps): JSX.Element {
  const behavior = createBehavior(inputNumberBehavior, () => NONE);
  const locked = () => Boolean(props.disabled || props.readOnly || props.readonly);
  return (
    <div {...domAttrs(inputWrapperAttrs(options(props))!)} ref={behavior.ref}>
      <Control {...props} />
      <span {...domAttrs(inputStepsAttrs())}>
        <button {...domAttrs(inputStepAttrs(-1))} disabled={locked()}>
          <Icon glyph={minus} />
        </button>
        <button {...domAttrs(inputStepAttrs(1))} disabled={locked()}>
          <Icon glyph={plus} />
        </button>
      </span>
    </div>
  );
}

/** `<input>` 本身;多出来的原生属性和 `ref` 都落在它上面。 */
function Control(props: InputProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "type",
    "size",
    "invalid",
    "value",
    "defaultValue",
    "onValueChange",
    "onInput",
    "onFilesChange",
    "ariaLabel",
    "autoFocus",
    "autoComplete",
    "class",
    "ref",
  ]);
  // 种类在这个分支里不变;文件框的值只能由用户选。
  const file = props.type === "file";
  const text = createTextValue(
    () => (file ? undefined : local.value),
    file ? undefined : local.defaultValue,
    (next) => local.onValueChange?.(next),
  );
  let element!: HTMLInputElement;
  onMount(() => {
    if (local.autoFocus) element.focus();
  });
  return (
    <input
      {...rest}
      {...domAttrs(inputAttrs(options(props)))}
      class={cx("zx-input", local.class)}
      type={local.type ?? "text"}
      aria-label={local.ariaLabel}
      autocomplete={local.autoComplete}
      value={text.initial}
      onInput={(event) => {
        callHandler(local.onInput, event);
        if (!file) text.input(event.currentTarget.value);
      }}
      ref={mergeRefs((node: HTMLInputElement) => {
        element = node;
        text.ref(node);
      }, local.ref)}
    />
  );
}
