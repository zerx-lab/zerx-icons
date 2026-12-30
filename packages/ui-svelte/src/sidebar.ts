import type { SidebarDot, SidebarPeek, SidebarSide, SidebarSize, SidebarStatus, SidebarVariant, SidebarCollapsible } from "@zerx-ui/core/sidebar";
import type { Snippet } from "svelte";
import type { HTMLAnchorAttributes, HTMLAttributes, HTMLButtonAttributes, HTMLInputAttributes, HTMLLiAttributes } from "svelte/elements";
import type { ChildProps } from "./adapter.svelte";
import type { ButtonProps } from "./button";
import { sidebarContext } from "./context";

export { default as Sidebar } from "./Sidebar.svelte";
export { default as SidebarContent } from "./SidebarContent.svelte";
export { default as SidebarFooter } from "./SidebarFooter.svelte";
export { default as SidebarGroup } from "./SidebarGroup.svelte";
export { default as SidebarGroupAction } from "./SidebarGroupAction.svelte";
export { default as SidebarGroupActions } from "./SidebarGroupActions.svelte";
export { default as SidebarGroupContent } from "./SidebarGroupContent.svelte";
export { default as SidebarGroupLabel } from "./SidebarGroupLabel.svelte";
export { default as SidebarHeader } from "./SidebarHeader.svelte";
export { default as SidebarInput } from "./SidebarInput.svelte";
export { default as SidebarInset } from "./SidebarInset.svelte";
export { default as SidebarMenu } from "./SidebarMenu.svelte";
export { default as SidebarMenuAction } from "./SidebarMenuAction.svelte";
export { default as SidebarMenuActions } from "./SidebarMenuActions.svelte";
export { default as SidebarMenuBadge } from "./SidebarMenuBadge.svelte";
export { default as SidebarMenuButton } from "./SidebarMenuButton.svelte";
export { default as SidebarMenuItem, default as SidebarMenuSubItem } from "./SidebarMenuItem.svelte";
export { default as SidebarMenuSkeleton } from "./SidebarMenuSkeleton.svelte";
export { default as SidebarMenuSub } from "./SidebarMenuSub.svelte";
export { default as SidebarMenuSubButton } from "./SidebarMenuSubButton.svelte";
export { default as SidebarProvider } from "./SidebarProvider.svelte";
export { default as SidebarRail } from "./SidebarRail.svelte";
export { default as SidebarSeparator } from "./SidebarSeparator.svelte";
export { default as SidebarTrigger } from "./SidebarTrigger.svelte";
export type {
  SidebarCollapsible,
  SidebarDot,
  SidebarPeek,
  SidebarSide,
  SidebarSize,
  SidebarStatus,
  SidebarVariant,
} from "@zerx-ui/core/sidebar";

/** `useSidebar()` 的返回值;字段都是响应式的,不要解构后长期持有。 */
export interface SidebarContextValue {
  readonly state: "expanded" | "collapsed";
  readonly open: boolean;
  setOpen: (open: boolean | ((previous: boolean) => boolean)) => void;
  readonly openMobile: boolean;
  setOpenMobile: (open: boolean | ((previous: boolean) => boolean)) => void;
  readonly isMobile: boolean;
  toggleSidebar: () => void;
  readonly isPeeking: boolean;
  readonly width: string;
  readonly side: SidebarSide;
  readonly shortcut: string | null;
  readonly peek: SidebarPeek;
}

export interface SidebarInternalValue extends SidebarContextValue {
  readonly widthMobile: string;
  readonly dragging: boolean;
  setDragging: (dragging: boolean) => void;
  resize: (width: number) => void;
  setSide: (side: SidebarSide) => void;
  /** `SidebarProvider` 的根元素。 */
  readonly root: HTMLElement | null;
}

export interface SidebarGroupValue {
  readonly open: boolean;
  toggle: () => void;
  readonly id: string;
}

/** 在组件初始化时调用,所在组件要放在 `<SidebarProvider>` 里。 */
export function useSidebar(): SidebarContextValue {
  return sidebarContext.require("useSidebar()");
}

type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type SidebarProviderProps = DivProps & {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  persist?: boolean;
  peek?: SidebarPeek;
  shortcut?: string | null;
  mobileBreakpoint?: number;
  width?: string;
  widthMobile?: string;
};

export type SidebarProps = DivProps & {
  side?: SidebarSide;
  variant?: SidebarVariant;
  collapsible?: SidebarCollapsible;
  rail?: boolean;
  railTooltipOpen?: boolean;
  bordered?: boolean;
};

export type SidebarTriggerProps = Omit<ButtonProps, "size" | "variant" | "label"> & { size?: "icon" | "icon-compact" };

export type SidebarRailProps = HTMLButtonAttributes & { tooltipOpen?: boolean; ref?: HTMLButtonElement | null };

export type SidebarInsetProps = HTMLAttributes<HTMLElement> & { ref?: HTMLElement | null };
export type SidebarHeaderProps = DivProps;
export type SidebarFooterProps = DivProps;
export type SidebarSeparatorProps = DivProps;
export type SidebarGroupContentProps = DivProps;

export type SidebarInputProps = Omit<HTMLInputAttributes, "value" | "defaultValue"> & {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  ref?: HTMLInputElement | null;
};

export type SidebarContentProps = DivProps & { viewportClassName?: string };

export type SidebarGroupProps = DivProps & {
  collapsible?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  /** 标签与分区动作:它们留在组头,折叠时不收起;其余内容写在 children。 */
  header?: Snippet;
};

export type SidebarGroupLabelProps = Omit<DivProps, "ref"> & {
  /** 可折叠的分区里是 `<button>`,否则是 `<div>`。 */
  ref?: HTMLElement | null;
  /** 用自己的元素:展开第一个参数,里面渲染第二个参数。 */
  child?: Snippet<[ChildProps, Snippet]>;
  /** 排在文字之后的元素。 */
  trailing?: Snippet;
};

export type SidebarGroupActionProps = HTMLButtonAttributes & {
  label?: string;
  /** 用自己的元素:把收到的属性展开上去。 */
  child?: Snippet<[ChildProps]>;
  ref?: HTMLButtonElement | null;
};

export type SidebarGroupActionsProps = DivProps;

export type SidebarMenuProps = DivProps & {
  size?: SidebarSize;
  focusRing?: boolean;
};

export type SidebarMenuItemProps = HTMLLiAttributes & { ref?: HTMLLIElement | null };
export type SidebarMenuSubItemProps = SidebarMenuItemProps;

/** 行里的部件:`children` 是文字,图标放 `icon`,文字之后的元素放 `trailing`。 */
interface RowParts {
  icon?: Snippet | undefined;
  trailing?: Snippet | undefined;
}

export type SidebarMenuButtonProps = Omit<HTMLButtonAttributes, "type" | "disabled"> &
  RowParts & {
    isActive?: boolean;
    status?: SidebarStatus;
    dot?: SidebarDot;
    size?: "default" | "sm" | "lg";
    variant?: "default" | "outline";
    disabled?: boolean;
    child?: Snippet<[ChildProps, Snippet]>;
    ref?: HTMLButtonElement | null;
  };

export type SidebarMenuSubButtonProps = Omit<HTMLAnchorAttributes, "type"> &
  RowParts & {
    size?: "sm" | "md";
    isActive?: boolean;
    child?: Snippet<[ChildProps, Snippet]>;
    ref?: HTMLElement | null;
  };

export type SidebarMenuActionProps = SidebarGroupActionProps & { showOnHover?: boolean };

export type SidebarMenuActionsProps = DivProps & { showOnHover?: boolean };

export type SidebarMenuBadgeProps = HTMLAttributes<HTMLSpanElement> & { ref?: HTMLSpanElement | null };

export type SidebarMenuSkeletonProps = DivProps & { showIcon?: boolean };

export type SidebarMenuSubProps = DivProps & { open?: boolean };
