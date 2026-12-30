import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/switch.css";
import { cx } from "@zerx-ui/core/attrs";
import { switchAttrs, switchBehavior, switchTrackAttrs, type SwitchSize } from "@zerx-ui/core/switch";
import { useId, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";

export type { SwitchSize } from "@zerx-ui/core/switch";

export interface SwitchProps extends Omit<HTMLAttributes<HTMLDivElement>, "children" | "onChange"> {
  label: string;
  checked?: boolean;
  defaultChecked?: boolean;
  onCheckedChange?: (checked: boolean) => void;
  disabled?: boolean;
  size?: SwitchSize;
  ref?: Ref<HTMLDivElement>;
}

export function Switch({
  label,
  checked,
  defaultChecked = false,
  onCheckedChange,
  disabled,
  size,
  className,
  ref,
  ...props
}: SwitchProps): ReactNode {
  const [state, setChecked] = useControllable(checked, defaultChecked, onCheckedChange);
  const labelId = useId();
  const [behaviorRef] = useBehavior(switchBehavior, { checked: state, disabled, onCheckedChange: setChecked });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(switchAttrs({ checked: state, disabled, size }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <button {...reactProps(switchTrackAttrs({ checked: state, disabled, labelId }))} type="button">
        <span data-part="thumb" aria-hidden="true" />
      </button>
      <span data-part="label" id={labelId}>
        {label}
      </span>
    </div>
  );
}
