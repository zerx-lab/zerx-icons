import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-copy.css";
import { cx } from "@zerx-ui/core/attrs";
import { copy } from "@zerx-ui/core/glyphs";
import {
  inputCopyActionAttrs,
  inputCopyAttrs,
  inputCopyBehavior,
  inputCopyButtonAttrs,
  inputCopyIdle,
  inputCopyItemAttrs,
  inputCopyLabelAttrs,
  inputCopyMarkAttrs,
  inputCopyMarks,
  inputCopySizerAttrs,
  inputCopyStatuses,
  inputCopySwapAttrs,
  inputCopyText,
  inputCopyTextAttrs,
  inputCopyValueAttrs,
  type InputCopyOptions,
} from "@zerx-ui/core/input-copy";
import { useId, useState, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { Tooltip } from "./tooltip.tsx";

export type { InputCopyAlign, InputCopyVariant } from "@zerx-ui/core/input-copy";

export interface InputCopyProps extends Omit<HTMLAttributes<HTMLDivElement>, "onCopy" | "children">, InputCopyOptions {
  value: string;
  label?: string;
  onCopy?: () => void;
  ref?: Ref<HTMLDivElement>;
}

export function InputCopy({
  value,
  label,
  variant = "icon",
  align = "right",
  size,
  disabled,
  onCopy,
  className,
  ref,
  ...props
}: InputCopyProps): ReactNode {
  const [state, setState] = useState(inputCopyIdle);
  const [wanted, setWanted] = useState(false);
  const id = useId();
  const labelId = useId();
  const [copyRef] = useBehavior(inputCopyBehavior, {
    value,
    disabled,
    tooltipShown: state.tooltip ?? wanted,
    onCopy,
    onStateChange: setState,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(copyRef, ref);
  const attrs = reactProps(inputCopyAttrs({ variant, align, size, disabled }));

  const text = (
    <span {...reactProps(inputCopyValueAttrs())}>
      <mark {...reactProps(inputCopyMarkAttrs())}>{value}</mark>
    </span>
  );
  const action = (
    <span {...reactProps(inputCopyActionAttrs())}>
      <span {...reactProps(inputCopySwapAttrs())}>
        {inputCopyStatuses.map((status) => (
          <span key={status} {...reactProps(inputCopyItemAttrs(status))}>
            {status === "idle" ? (
              <Icon glyph={copy} />
            ) : (
              <svg
                viewBox={inputCopyMarks[status].viewBox}
                fill="none"
                stroke="currentColor"
                strokeWidth={variant === "button" ? 2 : 1.5}
                strokeLinecap="round"
                strokeLinejoin="round"
                aria-hidden="true"
              >
                <path d={inputCopyMarks[status].path} pathLength={1} />
              </svg>
            )}
            {variant === "button" && (
              <span {...reactProps(inputCopyTextAttrs())}>
                <span {...reactProps(inputCopySizerAttrs())}>{inputCopyText.copied}</span>
                <span>{inputCopyText[status]}</span>
              </span>
            )}
          </span>
        ))}
      </span>
    </span>
  );
  const button = (
    <button
      {...reactProps(
        inputCopyButtonAttrs({ id, labelId: label ? labelId : undefined, disabled, status: state.status }),
      )}
    >
      {align === "left" ? action : text}
      {align === "left" ? text : action}
    </button>
  );

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      {label && <span {...reactProps(inputCopyLabelAttrs({ id: labelId }))}>{label}</span>}
      {variant === "icon" ? (
        <Tooltip content={state.hint} open={state.tooltip} onOpenChange={setWanted} delayDuration={500} sideOffset={2}>
          {button}
        </Tooltip>
      ) : (
        button
      )}
    </div>
  );
}
