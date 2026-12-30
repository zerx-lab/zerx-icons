import { cx } from "@zerx-ui/core/attrs";
import {
  radioGroupAttrs,
  radioGroupBehavior,
  radioInputAttrs,
  radioItemAttrs,
  type RadioGroupSize,
} from "@zerx-ui/core/radio-group";
import {
  children,
  createContext,
  createEffect,
  createUniqueId,
  on,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/radio-group.css";

export type { RadioGroupSize };

interface RadioGroupState {
  value: Accessor<string | undefined>;
  /** 没有表单字段时不渲染原生 radio。 */
  name: Accessor<string | undefined>;
  required: Accessor<boolean>;
}

const RadioGroupContext = createContext<RadioGroupState>({
  value: () => undefined,
  name: () => undefined,
  required: () => false,
});

export type RadioGroupProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onChange"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  size?: RadioGroupSize;
  name?: string;
  required?: boolean;
  ariaLabel?: string;
};

export function RadioGroup(props: RadioGroupProps): JSX.Element {
  const [local, rest] = splitProps(props, [
    "value",
    "defaultValue",
    "onValueChange",
    "size",
    "name",
    "required",
    "ariaLabel",
    "class",
    "children",
    "ref",
  ]);
  const [selected, setSelected] = createControllable<string | undefined>(
    () => local.value,
    local.defaultValue,
    (next) => {
      if (next !== undefined) local.onValueChange?.(next);
    },
  );
  const id = createUniqueId();
  const options = () => ({ value: selected(), onValueChange: setSelected });
  const behavior = createBehavior(radioGroupBehavior, options);
  const context: RadioGroupState = {
    value: selected,
    name: () => local.name ?? (local.required ? id : undefined),
    required: () => local.required ?? false,
  };

  return (
    <div
      {...rest}
      {...domAttrs(radioGroupAttrs({ size: local.size, ariaLabel: local.ariaLabel }))}
      class={cx("zx-radio-group", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="indicator" aria-hidden="true" />
      <div data-part="highlight" aria-hidden="true" />
      <RadioGroupContext.Provider value={context}>
        <Rows onChange={() => behavior.handle()?.update(options())}>{local.children}</Rows>
      </RadioGroupContext.Provider>
      <div data-part="focus-ring" aria-hidden="true" />
    </div>
  );
}

/** 行或隐藏 input 增减后让行为重新同步 `checked`(React 靠组重新渲染做到)。 */
function Rows(props: { onChange: () => void; children: JSX.Element }): JSX.Element {
  const rows = children(() => props.children);
  createEffect(on(rows, () => props.onChange(), { defer: true }));
  return <>{rows()}</>;
}

export type RadioItemProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "children"> & {
  value: string;
  label: string;
};

export function RadioItem(props: RadioItemProps): JSX.Element {
  const group = useContext(RadioGroupContext);
  const [local, rest] = splitProps(props, ["value", "label", "class"]);
  const checked = () => group.value() === local.value;
  const row = (
    <div
      {...rest}
      {...domAttrs(
        radioItemAttrs({ value: local.value, label: local.label, checked: checked(), tabStop: checked() }),
      )}
      class={local.class}
    >
      <span data-part="circle" aria-hidden="true">
        <span data-part="dot" />
      </span>
      <span data-part="text">
        <span aria-hidden="true">{local.label}</span>
        <span>{local.label}</span>
      </span>
    </div>
  );

  // 没有表单字段时只返回行本身:Tooltip 这类部件要能直接挂到它上面。
  return (
    <Show when={group.name() !== undefined} fallback={row}>
      {[
        row,
        <input
          type="radio"
          {...domAttrs(radioInputAttrs())}
          name={group.name()}
          value={local.value}
          required={group.required()}
        />,
      ]}
    </Show>
  );
}
