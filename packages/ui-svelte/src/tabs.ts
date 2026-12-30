import type { TabsSize } from "@zerx-ui/core/tabs";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLButtonAttributes } from "svelte/elements";

export { default as Tabs } from "./Tabs.svelte";
export { default as TabsItem } from "./TabsItem.svelte";
export { default as TabsList } from "./TabsList.svelte";
export { default as TabsPanel } from "./TabsPanel.svelte";
export type { TabsSize };

export interface TabsProps {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  activeLabel?: boolean;
  size?: TabsSize;
  children?: Snippet;
}

export type TabsListProps = HTMLAttributes<HTMLDivElement> & {
  ariaLabel?: string;
  ref?: HTMLDivElement | null;
};

export type TabsItemProps = Omit<HTMLButtonAttributes, "children" | "value"> & {
  value: string;
  label: string;
  icon?: Snippet;
  ref?: HTMLButtonElement | null;
};

export type TabsPanelProps = HTMLAttributes<HTMLDivElement> & {
  value: string;
  ref?: HTMLDivElement | null;
};
