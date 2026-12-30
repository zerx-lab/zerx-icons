import { cx } from "@zerx-ui/core/attrs";
import { minus, plus } from "@zerx-ui/core/glyphs";
import {
  formatNumber,
  numberFieldAttrs,
  numberFieldBehavior,
  numberFieldGroupAttrs,
  numberFieldGroupBehavior,
  numberFieldHighlightAttrs,
  numberFieldInputAttrs,
  numberFieldInputMode,
  numberFieldScrubAttrs,
  numberFieldScrubSizerAttrs,
  numberFieldScrubTextAttrs,
  numberFieldStepperAttrs,
  numberFieldStepperDisabled,
  numberFieldSteppersAttrs,
  type NumberFieldFormat,
  type NumberFieldOptions,
} from "@zerx-ui/core/number-field";
import {
  batch,
  createContext,
  createMemo,
  createSignal,
  createUniqueId,
  onMount,
  Show,
  splitProps,
  untrack,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/number-field.css";

export { parseNumber } from "@zerx-ui/core/number-field";
export type { NumberFieldFormat };

const NONE = {};

/** 写在 `NumberField` 上、落到输入框的属性。 */
interface InputOwnProps {
  placeholder?: string;
  required?: boolean;
  autoFocus?: boolean;
  ariaLabel?: string;
  ariaLabelledby?: string;
  ariaDescribedby?: string;
}

interface NumberFieldContextValue {
  options: Accessor<NumberFieldOptions>;
  inputId: Accessor<string>;
  input: InputOwnProps;
  keyDown: { current?: (event: KeyboardEvent) => void };
}

const NumberFieldContext = createContext<NumberFieldContextValue>();

function useNumberField(part: string): NumberFieldContextValue {
  const field = useContext(NumberFieldContext);
  if (!field) throw new Error(`${part} 要放在 NumberField 里`);
  return field;
}

export type NumberFieldProps = Omit<
  JSX.HTMLAttributes<HTMLDivElement>,
  "onChange" | "id" | "autofocus"
> &
  Omit<NumberFieldOptions, "value"> &
  InputOwnProps & {
    value?: number | null;
    defaultValue?: number | null;
    onValueChange?: (value: number | null) => void;
    /** 输入框的 id。 */
    id?: string;
    /** 以此名称随表单提交原始数字。 */
    name?: string;
  };

export function NumberField(props: NumberFieldProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "value",
    "defaultValue",
    "onValueChange",
    "min",
    "max",
    "step",
    "largeStep",
    "smallStep",
    "format",
    "locale",
    "size",
    "steppers",
    "disabled",
    "readOnly",
    "invalid",
    "placeholder",
    "required",
    "autoFocus",
    "ariaLabel",
    "ariaLabelledby",
    "ariaDescribedby",
    "id",
    "name",
    "class",
    "children",
    "ref",
  ]);
  const [current, setCurrent] = createControllable<number | null>(
    () => local.value,
    local.defaultValue ?? null,
    (next) => local.onValueChange?.(next),
  );
  const options = createMemo(
    (): NumberFieldOptions => ({
      value: current(),
      min: local.min,
      max: local.max,
      step: local.step,
      largeStep: local.largeStep,
      smallStep: local.smallStep,
      format: local.format,
      locale: local.locale,
      size: local.size,
      steppers: local.steppers ?? true,
      disabled: local.disabled,
      readOnly: local.readOnly,
      invalid: local.invalid,
    }),
  );
  const generated = createUniqueId();
  const context: NumberFieldContextValue = {
    options,
    inputId: () => local.id ?? generated,
    input: props,
    keyDown: {},
  };
  // 父级没接受新值时也要再 `update` 一次,行为才会把输入框退回去。
  const [revision, setRevision] = createSignal(0);
  const onValueChange = (next: number | null) =>
    batch(() => {
      setCurrent(next);
      setRevision((count) => count + 1);
    });
  const onInputKeyDown = (event: KeyboardEvent) => context.keyDown.current?.(event);
  const behavior = createBehavior(numberFieldBehavior, () => {
    revision();
    return { ...options(), onValueChange, onInputKeyDown };
  });

  return (
    <NumberFieldContext.Provider value={context}>
      <div
        {...rest}
        {...domAttrs(numberFieldAttrs(options()))}
        class={cx("zx-number-field", local.class)}
        ref={mergeRefs(behavior.ref, local.ref)}
      >
        {local.children ?? <NumberFieldGroup />}
        <Show when={local.name !== undefined}>
          {/* 之后的值归行为写。 */}
          <input type="hidden" name={local.name} disabled={local.disabled} value={untrack(current) ?? ""} />
        </Show>
      </div>
    </NumberFieldContext.Provider>
  );
}

export type NumberFieldScrubAreaProps = JSX.LabelHTMLAttributes<HTMLLabelElement> & {
  /** 默认 4。 */
  pixelsPerStep?: number;
};

export function NumberFieldScrubArea(props: NumberFieldScrubAreaProps): JSX.Element {
  const field = useNumberField("NumberFieldScrubArea");
  const [local, rest] = splitProps(props, ["pixelsPerStep", "children"]);
  return (
    <label
      {...rest}
      {...domAttrs(
        numberFieldScrubAttrs({
          pixelsPerStep: local.pixelsPerStep,
          disabled: field.options().disabled,
          readOnly: field.options().readOnly,
        }),
      )}
      for={field.inputId()}
    >
      <span {...domAttrs(numberFieldScrubSizerAttrs())}>{local.children}</span>
      <span {...domAttrs(numberFieldScrubTextAttrs())}>{local.children}</span>
    </label>
  );
}

export type NumberFieldGroupProps = JSX.HTMLAttributes<HTMLDivElement>;

export function NumberFieldGroup(props: NumberFieldGroupProps): JSX.Element {
  const field = useNumberField("NumberFieldGroup");
  const [local, rest] = splitProps(props, ["children", "ref"]);
  const highlight = createBehavior(numberFieldGroupBehavior, () => NONE);
  return (
    <div {...rest} {...domAttrs(numberFieldGroupAttrs())} ref={mergeRefs(highlight.ref, local.ref)}>
      <div {...domAttrs(numberFieldHighlightAttrs())} />
      {local.children ?? (
        <>
          <NumberFieldInput />
          <Show when={field.options().steppers}>
            <span {...domAttrs(numberFieldSteppersAttrs())}>
              <NumberFieldDecrement />
              <NumberFieldIncrement />
            </span>
          </Show>
        </>
      )}
    </div>
  );
}

export type NumberFieldInputProps = Omit<
  JSX.InputHTMLAttributes<HTMLInputElement>,
  "value" | "onKeyDown" | "size" | "type"
> & {
  /** 先于内置按键处理执行;阻止默认行为即跳过内置处理。 */
  onKeyDown?: (event: KeyboardEvent) => void;
};

export function NumberFieldInput(props: NumberFieldInputProps): JSX.Element {
  const field = useNumberField("NumberFieldInput");
  const [local, rest] = splitProps(props, ["onKeyDown", "ref"]);
  field.keyDown.current = (event) => local.onKeyDown?.(event);
  // 之后的文字归行为写,框架不绑 `value`。
  const { value, locale, format } = untrack(field.options);
  const initial = formatNumber(value, locale, format);
  let element!: HTMLInputElement;
  onMount(() => {
    if (field.input.autoFocus) element.focus();
  });
  return (
    <input
      {...rest}
      {...domAttrs(numberFieldInputAttrs(field.options()))}
      id={field.inputId()}
      type="text"
      inputmode={numberFieldInputMode(field.options())}
      autocomplete="off"
      autocorrect="off"
      spellcheck={false}
      placeholder={field.input.placeholder}
      required={field.input.required}
      aria-label={field.input.ariaLabel}
      aria-labelledby={field.input.ariaLabelledby}
      aria-describedby={field.input.ariaDescribedby}
      disabled={field.options().disabled}
      readOnly={field.options().readOnly}
      value={initial}
      ref={mergeRefs((node: HTMLInputElement) => {
        element = node;
        node.defaultValue = initial;
      }, local.ref)}
    />
  );
}

export type NumberFieldDecrementProps = JSX.ButtonHTMLAttributes<HTMLButtonElement>;
export type NumberFieldIncrementProps = JSX.ButtonHTMLAttributes<HTMLButtonElement>;

function stepper(props: JSX.ButtonHTMLAttributes<HTMLButtonElement>, direction: 1 | -1, part: string): JSX.Element {
  const field = useNumberField(part);
  const [local, rest] = splitProps(props, ["children"]);
  return (
    <button
      {...rest}
      {...domAttrs(
        numberFieldStepperAttrs(direction, {
          controls: field.inputId(),
          disabled: numberFieldStepperDisabled(field.options(), direction),
        }),
      )}
    >
      {local.children ?? <Icon glyph={direction > 0 ? plus : minus} />}
    </button>
  );
}

export function NumberFieldDecrement(props: NumberFieldDecrementProps): JSX.Element {
  return stepper(props, -1, "NumberFieldDecrement");
}

export function NumberFieldIncrement(props: NumberFieldIncrementProps): JSX.Element {
  return stepper(props, 1, "NumberFieldIncrement");
}
