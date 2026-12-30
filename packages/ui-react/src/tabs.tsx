import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/tabs.css";
import { cx } from "@zerx-ui/core/attrs";
import { tabAttrs, tabPanelAttrs, tabsListAttrs, tabsListBehavior, type TabsSize } from "@zerx-ui/core/tabs";
import { createContext, useContext, useId, useState, type HTMLAttributes, type ReactNode, type Ref } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";

export type { TabsSize } from "@zerx-ui/core/tabs";

interface TabsState {
  value: string | undefined;
  setValue: (value: string) => void;
  /** 非受控且没给初值时记下第一个 tab,不触发 `onValueChange`。 */
  setFallback: (value: string) => void;
  baseId: string;
  activeLabel: boolean;
  size: TabsSize | undefined;
}

const TabsContext = createContext<TabsState | null>(null);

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
  children?: ReactNode;
}

export function Tabs({ value, defaultValue, onValueChange, activeLabel = false, size, children }: TabsProps): ReactNode {
  const [inner, setInner] = useState(defaultValue);
  const baseId = useId();
  const state: TabsState = {
    value: value ?? inner,
    setValue: (next) => {
      if (value === undefined) setInner(next);
      onValueChange?.(next);
    },
    setFallback: (next) => setInner((previous) => previous ?? next),
    baseId,
    activeLabel,
    size,
  };
  return <TabsContext value={state}>{children}</TabsContext>;
}

export interface TabsListProps extends HTMLAttributes<HTMLDivElement> {
  ariaLabel?: string;
  ref?: Ref<HTMLDivElement>;
}

export function TabsList({ ariaLabel, className, children, ref, ...props }: TabsListProps): ReactNode {
  const tabs = useTabs();
  const [behaviorRef] = useBehavior(tabsListBehavior, {
    value: tabs.value,
    activeLabel: tabs.activeLabel,
    onValueChange: tabs.setValue,
    onFallbackValue: tabs.setFallback,
  });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(tabsListAttrs({ ariaLabel, size: tabs.size, activeLabel: tabs.activeLabel }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
      <div data-part="indicator" aria-hidden="true" />
      <div data-part="highlight" aria-hidden="true" />
      <div data-part="highlight-ghost" aria-hidden="true" />
      {children}
      <div data-part="focus-ring" aria-hidden="true" />
    </div>
  );
}

export interface TabsItemProps extends Omit<HTMLAttributes<HTMLButtonElement>, "children"> {
  value: string;
  label: string;
  icon?: ReactNode;
  ref?: Ref<HTMLButtonElement>;
}

export function TabsItem({ value, label, icon, className, ...props }: TabsItemProps): ReactNode {
  const tabs = useTabs();
  const selected = tabs.value === value;
  const hasIcon = Boolean(icon);
  const attrs = reactProps(
    tabAttrs({
      value,
      label,
      selected,
      baseId: tabs.baseId,
      collapsed: tabs.activeLabel && hasIcon && !selected,
    }),
  );

  return (
    <button {...props} {...attrs} type="button" className={cx(attrs.className, className)}>
      {hasIcon && (
        <span data-part="icon" aria-hidden="true">
          {icon}
        </span>
      )}
      <span data-part="label">
        <span data-part="text">
          <span aria-hidden="true">{label}</span>
          <span>{label}</span>
        </span>
      </span>
    </button>
  );
}

export interface TabsPanelProps extends HTMLAttributes<HTMLDivElement> {
  value: string;
  ref?: Ref<HTMLDivElement>;
}

export function TabsPanel({ value, className, children, ...props }: TabsPanelProps): ReactNode {
  const tabs = useTabs();
  const selected = tabs.value === value;
  const attrs = reactProps(tabPanelAttrs({ value, baseId: tabs.baseId }));

  return (
    <div {...props} {...attrs} className={cx(attrs.className, className)} hidden={!selected}>
      {selected && children}
    </div>
  );
}
