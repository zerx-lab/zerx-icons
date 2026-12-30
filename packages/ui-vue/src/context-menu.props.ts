import type { MenuSize } from "@zerx-ui/core/menu";
import type { ContextMenuState } from "@zerx-ui/core/context-menu";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";
import type { MenuRootState } from "./menu-root.ts";

export const contextMenuProps = {
  /** 右键保留系统自带菜单。 */
  disabled: Boolean,
  /** 不传时继承祖先的设置。 */
  size: String as PropType<MenuSize>,
};

export const contextMenuTriggerProps = {
  /** 不渲染容器,属性和行为加到唯一子元素上。 */
  asChild: Boolean,
  /** 哪些右键目标打开菜单;可编辑区域总是留给系统菜单。 */
  filter: Function as PropType<(target: Element) => boolean>,
  disabled: Boolean,
};

export const contextMenuContentProps = {
  multiple: Boolean,
  sideOffset: Number,
  width: { type: Number, default: 288 },
  collisionPadding: { type: Number, default: 0 },
};

export type ContextMenuProps = ExtractPublicPropTypes<typeof contextMenuProps>;
export type ContextMenuTriggerProps = ExtractPublicPropTypes<typeof contextMenuTriggerProps>;
export type ContextMenuContentProps = ExtractPublicPropTypes<typeof contextMenuContentProps>;

export interface ContextMenuContext {
  /** 触发区与内容之间共用的指针锚点与焦点记录。 */
  state: ContextMenuState;
  root: MenuRootState;
}

export const contextMenuKey: InjectionKey<ContextMenuContext> = Symbol("zx-context-menu");

export function useContextMenu(): ContextMenuContext {
  const context = inject(contextMenuKey, null);
  if (!context) throw new Error("ContextMenu 的部件要放在 <ContextMenu> 里");
  return context;
}
