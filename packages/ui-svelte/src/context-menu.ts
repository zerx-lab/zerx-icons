import type { ContextMenuTriggerOptions } from "@zerx-ui/core/context-menu";
import type { MenuPopupOptions, MenuSize } from "@zerx-ui/core/menu";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";
import type { ChildProps } from "./adapter.svelte";

export { default as ContextMenu } from "./ContextMenu.svelte";
export { default as ContextMenuContent } from "./ContextMenuContent.svelte";
export { default as ContextMenuTrigger } from "./ContextMenuTrigger.svelte";

export interface ContextMenuProps {
  onOpenChange?: (open: boolean) => void;
  disabled?: boolean;
  size?: MenuSize;
  children?: Snippet;
}

export type ContextMenuTriggerProps = HTMLAttributes<HTMLDivElement> &
  Pick<ContextMenuTriggerOptions, "onOpen" | "filter" | "disabled"> & {
    /** 代替默认容器(`asChild`):把收到的属性展开到唯一子元素上。 */
    child?: Snippet<[ChildProps]>;
    ref?: HTMLDivElement | null;
  };

export type ContextMenuContentProps = HTMLAttributes<HTMLDivElement> &
  Pick<MenuPopupOptions, "multiple" | "sideOffset" | "width" | "collisionPadding"> & {
    ref?: HTMLDivElement | null;
  };
