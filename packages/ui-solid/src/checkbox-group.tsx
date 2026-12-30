import {
  checkboxBoxAttrs,
  checkboxGroupAttrs,
  checkboxGroupBehavior,
  checkboxItemAttrs,
} from "@zerx-ui/core/checkbox-group";
import { cx } from "@zerx-ui/core/attrs";
import { createContext, splitProps, useContext, type Accessor, type JSX } from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import { CheckboxMark, type CheckboxSize } from "./checkbox.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/checkbox-group.css";

const CheckboxGroupContext = createContext<Accessor<readonly string[]>>(() => []);

export type CheckboxGroupProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onChange"> & {
  value?: string[];
  defaultValue?: string[];
  onValueChange?: (value: string[]) => void;
  size?: CheckboxSize;
  ariaLabel?: string;
};

export function CheckboxGroup(props: CheckboxGroupProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "value",
    "defaultValue",
    "onValueChange",
    "size",
    "ariaLabel",
    "class",
    "children",
    "ref",
  ]);
  const [selected, setSelected] = createControllable(
    () => local.value,
    local.defaultValue ?? [],
    (next) => local.onValueChange?.(next),
  );
  const behavior = createBehavior(checkboxGroupBehavior, () => ({ value: selected(), onValueChange: setSelected }));

  return (
    <div
      {...rest}
      {...domAttrs(checkboxGroupAttrs({ size: local.size, ariaLabel: local.ariaLabel }))}
      class={cx("zx-checkbox-group", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="merge-layer" aria-hidden="true" />
      <div data-part="highlight" aria-hidden="true" />
      <CheckboxGroupContext.Provider value={selected}>{local.children}</CheckboxGroupContext.Provider>
      <div data-part="focus-ring" aria-hidden="true" />
    </div>
  );
}

export type CheckboxItemProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> & {
  value: string;
  label: string;
};

export function CheckboxItem(props: CheckboxItemProps): JSX.Element {
  const selected = useContext(CheckboxGroupContext);
  const [local, rest] = splitProps(props, ["value", "label", "class"]);
  const checked = () => selected().includes(local.value);

  return (
    <div
      {...rest}
      {...domAttrs(checkboxItemAttrs({ value: local.value, label: local.label, checked: checked() }))}
      class={local.class}
    >
      <span {...domAttrs(checkboxBoxAttrs(checked()))}>
        <CheckboxMark />
      </span>
      <span data-part="text">
        <span aria-hidden="true">{local.label}</span>
        <span>{local.label}</span>
      </span>
    </div>
  );
}
