import type {
  SidebarCollapsible,
  SidebarDot,
  SidebarPeek,
  SidebarSide,
  SidebarSize,
  SidebarStatus,
  SidebarVariant,
} from "@zerx-ui/core/sidebar";
import { SIDEBAR_BREAKPOINT, SIDEBAR_WIDTH, SIDEBAR_WIDTH_MOBILE } from "@zerx-ui/core/sidebar";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export const sidebarProviderProps = {
  /** 受控的展开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: { type: Boolean, default: true },
  persist: { type: Boolean, default: true },
  peek: { type: String as PropType<SidebarPeek>, default: "none" },
  /** 不传用这一侧的默认键,`null` 关闭。 */
  shortcut: { type: String as PropType<string | null>, default: undefined },
  mobileBreakpoint: { type: Number, default: SIDEBAR_BREAKPOINT },
  width: { type: String, default: SIDEBAR_WIDTH },
  widthMobile: { type: String, default: SIDEBAR_WIDTH_MOBILE },
};

export const sidebarProps = {
  side: { type: String as PropType<SidebarSide>, default: "left" },
  variant: String as PropType<SidebarVariant>,
  collapsible: { type: String as PropType<SidebarCollapsible>, default: "offcanvas" },
  rail: { type: Boolean, default: true },
  railTooltipOpen: { type: Boolean, default: undefined },
  bordered: { type: Boolean, default: true },
};

export const sidebarTriggerProps = {
  size: { type: String as PropType<"icon" | "icon-compact">, default: "icon" },
};

export const sidebarRailProps = {
  tooltipOpen: { type: Boolean, default: undefined },
};

export const sidebarInputProps = {
  /** 受控值,可用 `v-model:value`。 */
  value: String,
  defaultValue: String,
};

export const sidebarContentProps = {
  viewportClassName: String,
};

export const sidebarGroupProps = {
  collapsible: Boolean,
  /** 受控的展开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: { type: Boolean, default: true },
};

export const sidebarGroupLabelProps = {
  asChild: Boolean,
};

export const sidebarGroupActionProps = {
  /** 可访问名称与 tooltip。 */
  label: String,
  asChild: Boolean,
};

export const sidebarMenuProps = {
  size: String as PropType<SidebarSize>,
  focusRing: { type: Boolean, default: true },
};

/** 图标走 `icon` 插槽。 */
export const sidebarMenuButtonProps = {
  isActive: Boolean,
  status: String as PropType<SidebarStatus>,
  dot: String as PropType<SidebarDot>,
  size: String as PropType<"default" | "sm" | "lg">,
  variant: String as PropType<"default" | "outline">,
  disabled: Boolean,
  asChild: Boolean,
};

/** 图标走 `icon` 插槽。 */
export const sidebarMenuSubButtonProps = {
  href: String,
  size: String as PropType<"sm" | "md">,
  isActive: Boolean,
  asChild: Boolean,
};

export const sidebarMenuActionProps = {
  ...sidebarGroupActionProps,
  showOnHover: Boolean,
};

export const sidebarMenuActionsProps = {
  showOnHover: Boolean,
};

export const sidebarMenuSkeletonProps = {
  showIcon: Boolean,
};

export const sidebarMenuSubProps = {
  open: { type: Boolean, default: true },
};

export type SidebarProviderProps = ExtractPublicPropTypes<typeof sidebarProviderProps>;
export type SidebarProps = ExtractPublicPropTypes<typeof sidebarProps>;
export type SidebarTriggerProps = ExtractPublicPropTypes<typeof sidebarTriggerProps>;
export type SidebarRailProps = ExtractPublicPropTypes<typeof sidebarRailProps>;
export type SidebarInputProps = ExtractPublicPropTypes<typeof sidebarInputProps>;
export type SidebarContentProps = ExtractPublicPropTypes<typeof sidebarContentProps>;
export type SidebarGroupProps = ExtractPublicPropTypes<typeof sidebarGroupProps>;
export type SidebarGroupLabelProps = ExtractPublicPropTypes<typeof sidebarGroupLabelProps>;
export type SidebarGroupActionProps = ExtractPublicPropTypes<typeof sidebarGroupActionProps>;
export type SidebarMenuProps = ExtractPublicPropTypes<typeof sidebarMenuProps>;
export type SidebarMenuButtonProps = ExtractPublicPropTypes<typeof sidebarMenuButtonProps>;
export type SidebarMenuSubButtonProps = ExtractPublicPropTypes<typeof sidebarMenuSubButtonProps>;
export type SidebarMenuActionProps = ExtractPublicPropTypes<typeof sidebarMenuActionProps>;
export type SidebarMenuActionsProps = ExtractPublicPropTypes<typeof sidebarMenuActionsProps>;
export type SidebarMenuSkeletonProps = ExtractPublicPropTypes<typeof sidebarMenuSkeletonProps>;
export type SidebarMenuSubProps = ExtractPublicPropTypes<typeof sidebarMenuSubProps>;

type Update = boolean | ((previous: boolean) => boolean);

/** `useSidebar()` 的返回值:响应式对象,解构会丢掉响应性。 */
export interface SidebarContextValue {
  readonly state: "expanded" | "collapsed";
  readonly open: boolean;
  setOpen: (open: Update) => void;
  readonly openMobile: boolean;
  setOpenMobile: (open: Update) => void;
  readonly isMobile: boolean;
  toggleSidebar: () => void;
  readonly isPeeking: boolean;
  readonly width: string;
  readonly side: SidebarSide;
  readonly shortcut: string | null;
  readonly peek: SidebarPeek;
}

/** 部件之间用的完整上下文。 */
export interface SidebarInternalValue extends SidebarContextValue {
  readonly widthMobile: string;
  readonly dragging: boolean;
  setDragging: (dragging: boolean) => void;
  resize: (width: number) => void;
  setSide: (side: SidebarSide) => void;
  /** Provider 的根元素。 */
  root: () => HTMLElement | null;
}

export interface SidebarGroupContext {
  collapsible: () => boolean;
  open: () => boolean;
  toggle: () => void;
  id: string;
}

export const sidebarKey: InjectionKey<SidebarInternalValue> = Symbol("zx-sidebar");
export const sidebarGroupKey: InjectionKey<SidebarGroupContext> = Symbol("zx-sidebar-group");

export function useSidebarInternal(): SidebarInternalValue {
  const context = inject(sidebarKey, null);
  if (!context) throw new Error("Sidebar 的部件和 useSidebar() 要放在 <SidebarProvider> 里");
  return context;
}

export function useSidebar(): SidebarContextValue {
  return useSidebarInternal();
}
