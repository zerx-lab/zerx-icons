import type {
  CommandMenuHint,
  CommandMenuItemData as ItemData,
  CommandMenuSize,
} from "@zerx-ui/core/command-menu";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLInputAttributes } from "svelte/elements";

export { default as CommandMenu } from "./CommandMenu.svelte";
export { default as CommandMenuDialog } from "./CommandMenuDialog.svelte";
export { default as CommandMenuEmpty } from "./CommandMenuEmpty.svelte";
export { default as CommandMenuFilters } from "./CommandMenuFilters.svelte";
export { default as CommandMenuFooter } from "./CommandMenuFooter.svelte";
export { default as CommandMenuInput } from "./CommandMenuInput.svelte";
export { default as CommandMenuItem } from "./CommandMenuItem.svelte";
export { default as CommandMenuList } from "./CommandMenuList.svelte";
export { default as CommandMenuPlatform } from "./ShortcutPlatform.svelte";
export { default as CommandMenuShortcut } from "./CommandMenuShortcut.svelte";
export { default as CommandMenuTabs } from "./CommandMenuTabs.svelte";
export type { CommandMenuHint, CommandMenuSize };

export type CommandMenuItemData = ItemData<Snippet>;

/** 只渲染一个 `<div>` 的部件。 */
type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type CommandMenuProps = Omit<DivProps, "onselect"> & {
  items: readonly CommandMenuItemData[];
  onSelect?: (item: CommandMenuItemData) => void;
  filter?: (item: CommandMenuItemData, query: string) => boolean;
  query?: string;
  defaultQuery?: string;
  onQueryChange?: (query: string) => void;
  suggestions?: readonly string[];
  suggestionsLabel?: string;
  closeOnSelect?: boolean;
  size?: CommandMenuSize;
};

export type CommandMenuInputProps = Omit<
  HTMLInputAttributes,
  "value" | "defaultValue" | "size" | "type" | "children"
> & {
  /** `null` 不显示图标。 */
  icon?: Snippet | null;
  ref?: HTMLInputElement | null;
};

export interface CommandMenuTab {
  value: string;
  label: string;
  icon?: Snippet | undefined;
}

export interface CommandMenuTabsProps {
  tabs: readonly CommandMenuTab[];
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  children?: Snippet;
}

export type CommandMenuFiltersProps = DivProps;

export type CommandMenuListProps = DivProps & {
  renderItem?: Snippet<[CommandMenuItemData]>;
};

export type CommandMenuItemProps = Omit<DivProps, "onselect"> & {
  value: string;
  label: string;
  description?: string | undefined;
  icon?: Snippet | undefined;
  /** 只显示,不绑定。 */
  shortcut?: string | undefined;
  disabled?: boolean | undefined;
  destructive?: boolean | undefined;
  /** 缺省用数据里这一行的 `onSelect`。 */
  onSelect?: (() => void) | undefined;
};

export type CommandMenuEmptyProps = DivProps;

export type CommandMenuFooterProps = DivProps & {
  /** 替换内置的提示和动作名。 */
  hints?: readonly CommandMenuHint[];
};

export interface CommandMenuShortcutProps {
  keys: string | readonly string[];
}

export interface CommandMenuDialogProps {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** `null` 不绑定。 */
  shortcut?: string | null;
  shortcutScope?: Element | null;
  title?: string;
  description?: string;
  modal?: boolean;
  container?: HTMLElement | null;
  children?: Snippet;
}
