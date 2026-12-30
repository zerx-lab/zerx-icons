import { cx } from "@zerx-ui/core/attrs";
import { tabAttrs, tabPanelAttrs, tabsListAttrs, tabsListBehavior, type TabsSize } from "@zerx-ui/core/tabs";
import {
  children,
  createContext,
  createSignal,
  createUniqueId,
  Show,
  splitProps,
  useContext,
  type Accessor,
  type JSX,
} from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/tabs.css";

export type { TabsSize };

interface TabsState {
  value: Accessor<string | undefined>;
  setValue: (value: string) => void;
  /** 非受控且没给初值时记下第一个 tab,不触发 `onValueChange`。 */
  setFallback: (value: string) => void;
  baseId: string;
  activeLabel: Accessor<boolean>;
  size: Accessor<TabsSize | undefined>;
}

const TabsContext = createContext<TabsState>();

function useTabs(): TabsState {
  const tabs = useContext(TabsContext);
  if (!tabs) throw new Error("TabsList、TabsItem、TabsPanel 要放在 Tabs 里");
  return tabs;
}

export interface TabsProps {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  activeLabel?: boolean;
  size?: TabsSize;
  children?: JSX.Element;
}

export function Tabs(props: TabsProps): JSX.Element {
  const [inner, setInner] = createSignal(props.defaultValue);
  const state: TabsState = {
    value: () => props.value ?? inner(),
    setValue: (next) => {
      if (props.value === undefined) setInner(next);
      props.onValueChange?.(next);
    },
    setFallback: (next) => setInner((previous) => previous ?? next),
    baseId: createUniqueId(),
    activeLabel: () => props.activeLabel ?? false,
    size: () => props.size,
  };
  return <TabsContext.Provider value={state}>{props.children}</TabsContext.Provider>;
}

export type TabsListProps = JSX.HTMLAttributes<HTMLDivElement> & {
  ariaLabel?: string;
};

export function TabsList(props: TabsListProps): JSX.Element {
  const tabs = useTabs();
  const [local, rest] = splitProps(props, ["ariaLabel", "class", "children", "ref"]);
  const items = children(() => local.children);
  const behavior = createBehavior(tabsListBehavior, () => {
    // tab 增减后让行为重新收放文字、补选中项。
    items();
    return {
      value: tabs.value(),
      activeLabel: tabs.activeLabel(),
      onValueChange: tabs.setValue,
      onFallbackValue: tabs.setFallback,
    };
  });

  return (
    <div
      {...rest}
      {...domAttrs(
        tabsListAttrs({ ariaLabel: local.ariaLabel, size: tabs.size(), activeLabel: tabs.activeLabel() }),
      )}
      class={cx("zx-tabs-list", local.class)}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <div data-part="indicator" aria-hidden="true" />
      <div data-part="highlight" aria-hidden="true" />
      <div data-part="highlight-ghost" aria-hidden="true" />
      {items()}
      <div data-part="focus-ring" aria-hidden="true" />
    </div>
  );
}

export type TabsItemProps = Omit<JSX.HTMLAttributes<HTMLButtonElement>, "children"> & {
  value: string;
  label: string;
  icon?: JSX.Element;
};

export function TabsItem(props: TabsItemProps): JSX.Element {
  const tabs = useTabs();
  const [local, rest] = splitProps(props, ["value", "label", "icon", "class"]);
  // 节点类的 prop 每读一次就新建一份 DOM,先解析成一份。
  const icon = children(() => local.icon);
  const hasIcon = () => Boolean(icon());
  const selected = () => tabs.value() === local.value;

  return (
    <button
      {...rest}
      {...domAttrs(
        tabAttrs({
          value: local.value,
          label: local.label,
          selected: selected(),
          baseId: tabs.baseId,
          collapsed: tabs.activeLabel() && hasIcon() && !selected(),
        }),
      )}
      type="button"
      class={local.class}
    >
      <Show when={hasIcon()}>
        <span data-part="icon" aria-hidden="true">
          {icon()}
        </span>
      </Show>
      <span data-part="label">
        <span data-part="text">
          <span aria-hidden="true">{local.label}</span>
          <span>{local.label}</span>
        </span>
      </span>
    </button>
  );
}

export type TabsPanelProps = JSX.HTMLAttributes<HTMLDivElement> & {
  value: string;
};

export function TabsPanel(props: TabsPanelProps): JSX.Element {
  const tabs = useTabs();
  const [local, rest] = splitProps(props, ["value", "class", "children"]);
  const selected = () => tabs.value() === local.value;

  return (
    <div
      {...rest}
      {...domAttrs(tabPanelAttrs({ value: local.value, baseId: tabs.baseId }))}
      class={cx("zx-tabs-panel", local.class)}
      hidden={!selected()}
    >
      <Show when={selected()}>{local.children}</Show>
    </div>
  );
}
