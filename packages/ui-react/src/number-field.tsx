import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/number-field.css";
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
  type NumberFieldOptions,
} from "@zerx-ui/core/number-field";
import {
  createContext,
  useContext,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type ComponentPropsWithRef,
  type HTMLAttributes,
  type InputHTMLAttributes,
  type ReactNode,
  type Ref,
  type RefObject,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";

export type { NumberFieldFormat } from "@zerx-ui/core/number-field";
export { parseNumber } from "@zerx-ui/core/number-field";

const NONE = {};

interface InputOwnProps {
  placeholder?: string;
  required?: boolean;
  autoFocus?: boolean;
  ariaLabel?: string;
  ariaLabelledby?: string;
  ariaDescribedby?: string;
}

interface NumberFieldScope {
  options: NumberFieldOptions;
  inputId: string;
  input: InputOwnProps;
  keyDown: RefObject<((event: KeyboardEvent) => void) | undefined>;
}

const NumberFieldContext = createContext<NumberFieldScope | null>(null);

function useNumberField(part: string): NumberFieldScope {
  const scope = useContext(NumberFieldContext);
  if (!scope) throw new Error(`${part} 要放在 NumberField 里`);
  return scope;
}

export interface NumberFieldProps
  extends Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onChange" | "id" | "placeholder" | "autoFocus">,
    Omit<NumberFieldOptions, "value">,
    InputOwnProps {
  value?: number | null;
  defaultValue?: number | null;
  onValueChange?: (value: number | null) => void;
  /** 输入框的 id。 */
  id?: string;
  /** 以此名称随表单提交原始数字。 */
  name?: string;
  ref?: Ref<HTMLDivElement>;
}

export function NumberField({
  value,
  defaultValue = null,
  onValueChange,
  min,
  max,
  step,
  largeStep,
  smallStep,
  format,
  locale,
  size,
  steppers = true,
  disabled,
  readOnly,
  invalid,
  placeholder,
  required,
  autoFocus,
  ariaLabel,
  ariaLabelledby,
  ariaDescribedby,
  id,
  name,
  className,
  children,
  ref,
  ...props
}: NumberFieldProps): ReactNode {
  const [current, setCurrent] = useControllable(value, defaultValue, onValueChange);
  const generated = useId();
  const keyDown = useRef<(event: KeyboardEvent) => void>(undefined);
  // 父级没接受新值时也要重新渲染一次,行为才能把输入框退回去。
  const [, setRevision] = useState(0);
  const options: NumberFieldOptions = {
    value: current,
    min,
    max,
    step,
    largeStep,
    smallStep,
    format,
    locale,
    size,
    steppers,
    disabled,
    readOnly,
    invalid,
  };
  const scope: NumberFieldScope = {
    options,
    inputId: id ?? generated,
    input: { placeholder, required, autoFocus, ariaLabel, ariaLabelledby, ariaDescribedby },
    keyDown,
  };
  const [fieldRef] = useBehavior(numberFieldBehavior, {
    ...options,
    onValueChange: (next) => {
      setCurrent(next);
      setRevision((revision) => revision + 1);
    },
    onInputKeyDown: (event) => keyDown.current?.(event),
  });
  const rootRef = useMergedRefs<HTMLDivElement>(fieldRef, ref);
  const attrs = reactProps(numberFieldAttrs(options));

  return (
    <NumberFieldContext value={scope}>
      <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
        {children ?? <NumberFieldGroup />}
        {name !== undefined && <input type="hidden" name={name} disabled={disabled} defaultValue={current ?? ""} />}
      </div>
    </NumberFieldContext>
  );
}

export type NumberFieldScrubAreaProps = ComponentPropsWithRef<"label"> & {
  /** 默认 4。 */
  pixelsPerStep?: number;
};

export function NumberFieldScrubArea({ pixelsPerStep, children, ...props }: NumberFieldScrubAreaProps): ReactNode {
  const { options, inputId } = useNumberField("NumberFieldScrubArea");
  const { disabled, readOnly } = options;
  return (
    <label {...props} {...reactProps(numberFieldScrubAttrs({ pixelsPerStep, disabled, readOnly }))} htmlFor={inputId}>
      <span {...reactProps(numberFieldScrubSizerAttrs())}>{children}</span>
      <span {...reactProps(numberFieldScrubTextAttrs())}>{children}</span>
    </label>
  );
}

export type NumberFieldGroupProps = ComponentPropsWithRef<"div">;

export function NumberFieldGroup({ children, ref, ...props }: NumberFieldGroupProps): ReactNode {
  const { options } = useNumberField("NumberFieldGroup");
  const [highlightRef] = useBehavior(numberFieldGroupBehavior, NONE);
  const groupRef = useMergedRefs<HTMLDivElement>(highlightRef, ref);
  return (
    <div {...props} {...reactProps(numberFieldGroupAttrs())} ref={groupRef}>
      <div {...reactProps(numberFieldHighlightAttrs())} />
      {children ?? (
        <>
          <NumberFieldInput />
          {options.steppers && (
            <span {...reactProps(numberFieldSteppersAttrs())}>
              <NumberFieldDecrement />
              <NumberFieldIncrement />
            </span>
          )}
        </>
      )}
    </div>
  );
}

export interface NumberFieldInputProps
  extends Omit<InputHTMLAttributes<HTMLInputElement>, "value" | "defaultValue" | "onKeyDown" | "size" | "type"> {
  /** 先于内置按键处理执行;阻止默认行为即跳过内置处理。 */
  onKeyDown?: (event: KeyboardEvent) => void;
  ref?: Ref<HTMLInputElement>;
}

export function NumberFieldInput({ onKeyDown, ...props }: NumberFieldInputProps): ReactNode {
  const { options, inputId, input, keyDown } = useNumberField("NumberFieldInput");
  useLayoutEffect(() => {
    keyDown.current = onKeyDown;
  });
  return (
    <input
      {...props}
      {...reactProps(numberFieldInputAttrs(options))}
      id={inputId}
      type="text"
      inputMode={numberFieldInputMode(options)}
      autoComplete="off"
      autoCorrect="off"
      spellCheck={false}
      placeholder={input.placeholder}
      required={input.required}
      autoFocus={input.autoFocus}
      aria-label={input.ariaLabel}
      aria-labelledby={input.ariaLabelledby}
      aria-describedby={input.ariaDescribedby}
      disabled={options.disabled}
      readOnly={options.readOnly}
      // 之后的文字归行为写,框架不绑 `value`。
      defaultValue={formatNumber(options.value, options.locale, options.format)}
    />
  );
}

export type NumberFieldDecrementProps = ComponentPropsWithRef<"button">;
export type NumberFieldIncrementProps = ComponentPropsWithRef<"button">;

function Stepper({
  direction,
  part,
  children,
  ...props
}: ComponentPropsWithRef<"button"> & { direction: 1 | -1; part: string }): ReactNode {
  const { options, inputId } = useNumberField(part);
  const attrs = numberFieldStepperAttrs(direction, {
    controls: inputId,
    disabled: numberFieldStepperDisabled(options, direction),
  });
  return (
    <button {...props} {...reactProps(attrs)}>
      {children ?? <Icon glyph={direction > 0 ? plus : minus} />}
    </button>
  );
}

export function NumberFieldDecrement(props: NumberFieldDecrementProps): ReactNode {
  return <Stepper {...props} direction={-1} part="NumberFieldDecrement" />;
}

export function NumberFieldIncrement(props: NumberFieldIncrementProps): ReactNode {
  return <Stepper {...props} direction={1} part="NumberFieldIncrement" />;
}
