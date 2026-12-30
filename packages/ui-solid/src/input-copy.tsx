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
  type InputCopyAlign,
  type InputCopyOptions,
  type InputCopyVariant,
} from "@zerx-ui/core/input-copy";
import { createSignal, createUniqueId, For, Show, splitProps, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import { Tooltip } from "./tooltip.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/input-copy.css";

export type { InputCopyAlign, InputCopyVariant };

export type InputCopyProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onCopy" | "children"> &
  InputCopyOptions & {
    value: string;
    label?: string;
    onCopy?: () => void;
  };

export function InputCopy(props: InputCopyProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "value",
    "label",
    "variant",
    "align",
    "size",
    "disabled",
    "onCopy",
    "class",
    "ref",
  ]);
  const [state, setState] = createSignal(inputCopyIdle);
  const [wanted, setWanted] = createSignal(false);
  const id = createUniqueId();
  const labelId = createUniqueId();
  const behavior = createBehavior(inputCopyBehavior, () => ({
    value: local.value,
    disabled: local.disabled,
    tooltipShown: state().tooltip ?? wanted(),
    onCopy: local.onCopy,
    onStateChange: setState,
  }));

  function Trigger(): JSX.Element {
    const text = (
      <span {...domAttrs(inputCopyValueAttrs())}>
        <mark {...domAttrs(inputCopyMarkAttrs())}>{local.value}</mark>
      </span>
    );
    const action = (
      <span {...domAttrs(inputCopyActionAttrs())}>
        <span {...domAttrs(inputCopySwapAttrs())}>
          <For each={inputCopyStatuses}>
            {(status) => (
              <span {...domAttrs(inputCopyItemAttrs(status))}>
                {status === "idle" ? (
                  <Icon glyph={copy} />
                ) : (
                  <svg
                    viewBox={inputCopyMarks[status].viewBox}
                    fill="none"
                    stroke="currentColor"
                    stroke-width={local.variant === "button" ? 2 : 1.5}
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                  >
                    <path d={inputCopyMarks[status].path} pathLength="1" />
                  </svg>
                )}
                <Show when={local.variant === "button"}>
                  <span {...domAttrs(inputCopyTextAttrs())}>
                    <span {...domAttrs(inputCopySizerAttrs())}>{inputCopyText.copied}</span>
                    <span>{inputCopyText[status]}</span>
                  </span>
                </Show>
              </span>
            )}
          </For>
        </span>
      </span>
    );
    return (
      <button
        {...domAttrs(
          inputCopyButtonAttrs({
            id,
            labelId: local.label ? labelId : undefined,
            disabled: local.disabled,
            status: state().status,
          }),
        )}
      >
        {local.align === "left" ? [action, text] : [text, action]}
      </button>
    );
  }

  return (
    <div
      {...rest}
      {...domAttrs(
        inputCopyAttrs({ variant: local.variant, align: local.align, size: local.size, disabled: local.disabled }),
      )}
      class={cx("zx-input-copy", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={local.label}>
        <span {...domAttrs(inputCopyLabelAttrs({ id: labelId }))}>{local.label}</span>
      </Show>
      <Show when={local.variant !== "button"} fallback={<Trigger />}>
        <Tooltip
          content={state().hint}
          open={state().tooltip}
          onOpenChange={setWanted}
          delayDuration={500}
          sideOffset={2}
        >
          <Trigger />
        </Tooltip>
      </Show>
    </div>
  );
}
