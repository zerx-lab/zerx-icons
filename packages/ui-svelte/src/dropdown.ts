import type {
  DropdownContentOptions,
  DropdownMenuOptions,
  DropdownSearchOptions,
  DropdownSize,
  DropdownSubContentOptions,
  DropdownSubOptions,
  DropdownSubTriggerOptions,
  DropdownTriggerOptions,
  MenuItemOptions,
} from "@zerx-ui/core/dropdown";
import type { MenuAlign, MenuSide } from "@zerx-ui/core/menu";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";
import type { ChildProps } from "./adapter.svelte";

export { canCreate, createItemLabel, filterByQuery } from "@zerx-ui/core/dropdown";
export { default as Dropdown } from "./Dropdown.svelte";
export { default as DropdownContent } from "./DropdownContent.svelte";
export { default as DropdownEmpty } from "./DropdownEmpty.svelte";
export { default as DropdownLabel } from "./DropdownLabel.svelte";
export { default as DropdownMenu } from "./DropdownMenu.svelte";
export { default as DropdownSearch } from "./DropdownSearch.svelte";
export { default as DropdownSeparator } from "./DropdownSeparator.svelte";
export { default as DropdownSub } from "./DropdownSub.svelte";
export { default as DropdownSubContent } from "./DropdownSubContent.svelte";
export { default as DropdownSubTrigger } from "./DropdownSubTrigger.svelte";
export { default as DropdownTrigger } from "./DropdownTrigger.svelte";
export { default as MenuItem } from "./MenuItem.svelte";
export type { DropdownSize, MenuAlign, MenuSide };

/** 弹层与行这类只渲染一个 `<div>` 的部件。 */
type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type DropdownProps = DivProps & {
  /** 可选行变为复选行。 */
  multiple?: boolean;
  size?: DropdownSize;
};

export type MenuItemProps = Omit<DivProps, "children" | "onselect"> &
  Pick<MenuItemOptions, "value" | "label" | "checked" | "disabled" | "destructive" | "closeOnClick"> & {
    icon?: Snippet;
    /** 图标之前的控件,它的点击不触发行。 */
    leading?: Snippet;
    /** 行尾的按键提示,只显示。 */
    shortcut?: string | readonly string[];
    onSelect?: () => void;
  };

export interface DropdownMenuProps extends Pick<
  DropdownMenuOptions,
  "open" | "defaultOpen" | "onOpenChange" | "disabled" | "size"
> {
  children?: Snippet;
}

export type DropdownTriggerProps = Omit<HTMLAttributes<HTMLElement>, "children"> &
  Pick<DropdownTriggerOptions, "disabled" | "openOnHover" | "delay" | "closeDelay"> & {
    /** 触发元素:把收到的属性展开到唯一的元素上。 */
    child: Snippet<[ChildProps]>;
  };

export type DropdownContentProps = DivProps &
  Pick<
    DropdownContentOptions,
    "multiple" | "side" | "align" | "sideOffset" | "collisionBoundary" | "collisionPadding" | "width"
  >;

export interface DropdownSubProps extends Pick<DropdownSubOptions, "open" | "defaultOpen" | "onOpenChange"> {
  children?: Snippet;
}

export type DropdownSubTriggerProps = Omit<DivProps, "children"> &
  Pick<DropdownSubTriggerOptions, "value" | "label" | "disabled"> & {
    icon?: Snippet;
  };

export type DropdownSubContentProps = DivProps &
  Pick<DropdownSubContentOptions, "multiple" | "sideOffset" | "alignOffset" | "width">;

export type DropdownSearchProps = Omit<DivProps, "children"> &
  Pick<DropdownSearchOptions, "value" | "defaultValue" | "onValueChange" | "placeholder" | "autoFocus" | "clearOnClose">;

export type DropdownEmptyProps = DivProps;
export type DropdownLabelProps = DivProps;
export type DropdownSeparatorProps = Omit<DivProps, "children">;
