/** dropdown、context-menu、select 等菜单类组件共用的部分。 */
import type { Menu, MenuSize } from "@zerx-ui/core/menu";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export const menuItemProps = {
  /** 行的稳定唯一标识。 */
  value: { type: String, required: true as const },
  /** 行文字,也用于 typeahead 和可访问名称。 */
  label: { type: String, required: true as const },
  /** 传了它(哪怕是 `false`)就是可选行;动作行不传。 */
  checked: { type: Boolean, default: undefined },
  disabled: Boolean,
  destructive: Boolean,
  /** 默认 `true`;`multiple` 面板里的可选行默认 `false`。 */
  closeOnClick: { type: Boolean, default: undefined },
  /** 行尾的按键提示,只显示。 */
  shortcut: [String, Array] as PropType<string | readonly string[]>,
};

export type MenuItemProps = ExtractPublicPropTypes<typeof menuItemProps>;

/** 行所在的面板:常驻面板或弹层。 */
export interface MenuPanelContext {
  menu: Menu;
  multiple: () => boolean;
  size: () => MenuSize | undefined;
  /** 弹层的打开状态;常驻面板没有。 */
  open?: () => boolean;
}

export const menuPanelKey: InjectionKey<MenuPanelContext> = Symbol("zx-menu-panel");

export function useMenuPanel(): MenuPanelContext {
  const context = inject(menuPanelKey, null);
  if (!context) throw new Error("菜单行必须放在菜单面板里");
  return context;
}
