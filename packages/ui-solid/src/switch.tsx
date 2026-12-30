import { cx } from "@zerx-ui/core/attrs";
import { switchAttrs, switchBehavior, switchTrackAttrs, type SwitchSize } from "@zerx-ui/core/switch";
import { createUniqueId, splitProps, type JSX } from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/switch.css";

export type { SwitchSize };

export type SwitchProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children" | "onChange"> & {
  label: string;
  checked?: boolean;
  defaultChecked?: boolean;
  onCheckedChange?: (checked: boolean) => void;
  disabled?: boolean;
  size?: SwitchSize;
};

export function Switch(props: SwitchProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "label",
    "checked",
    "defaultChecked",
    "onCheckedChange",
    "disabled",
    "size",
    "class",
    "ref",
  ]);
  const [checked, setChecked] = createControllable(
    () => local.checked,
    local.defaultChecked ?? false,
    (next) => local.onCheckedChange?.(next),
  );
  const labelId = createUniqueId();
  const behavior = createBehavior(switchBehavior, () => ({
    checked: checked(),
    disabled: local.disabled,
    onCheckedChange: setChecked,
  }));

  return (
    <div
      {...rest}
      {...domAttrs(switchAttrs({ checked: checked(), disabled: local.disabled, size: local.size }))}
      class={cx("zx-switch", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <button
        {...domAttrs(switchTrackAttrs({ checked: checked(), disabled: local.disabled, labelId }))}
        type="button"
      >
        <span data-part="thumb" aria-hidden="true" />
      </button>
      <span data-part="label" id={labelId}>
        {local.label}
      </span>
    </div>
  );
}
