import type {
  CommandMenuHint,
  CommandMenuItemData as ItemData,
  CommandMenuSection,
  CommandMenuSize,
} from "@zerx-ui/core/command-menu";
import { inject, type Component, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

/** `icon` 是组件(或 VNode)。 */
export type CommandMenuItemData = ItemData<Component>;

export interface CommandMenuTab {
  value: string;
  label: string;
  icon?: Component;
}

export const commandMenuProps = {
  items: { type: Array as PropType<readonly CommandMenuItemData[]>, required: true as const },
  /** 替换默认匹配。 */
  filter: Function as PropType<(item: CommandMenuItemData, query: string) => boolean>,
  /** 受控的输入文字,可用 `v-model:query`。 */
  query: String,
  defaultQuery: { type: String, default: "" },
  suggestions: Array as PropType<readonly string[]>,
  suggestionsLabel: String,
  /** 在对话框内时,选中后关闭。 */
  closeOnSelect: { type: Boolean, default: true },
  size: String as PropType<CommandMenuSize>,
};

export const commandMenuDialogProps = {
  /** 受控的打开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
  /** `null` 不绑定。 */
  shortcut: { type: String as PropType<string | null>, default: "mod+k" },
  shortcutScope: Object as PropType<Element | null>,
  title: { type: String, default: "Command menu" },
  description: { type: String, default: "Search for a command to run." },
  modal: { type: Boolean, default: true },
  container: Object as PropType<HTMLElement | null>,
};

export const commandMenuInputProps = {
  placeholder: String,
  /** `false` 不显示图标;换图标用 `icon` 插槽。 */
  icon: { type: Boolean, default: true },
};

export const commandMenuTabsProps = {
  tabs: { type: Array as PropType<readonly CommandMenuTab[]>, required: true as const },
  /** 受控的选中页签,可用 `v-model:value`。 */
  value: String,
  defaultValue: String,
};

/** 图标走 `icon` 插槽。 */
export const commandMenuItemProps = {
  value: { type: String, required: true as const },
  label: { type: String, required: true as const },
  description: String,
  /** 只显示,不绑定。 */
  shortcut: String,
  disabled: Boolean,
  destructive: Boolean,
  /** 缺省用数据里这一行的 `onSelect`;模板里写 `@select`。 */
  onSelect: Function as PropType<() => void>,
};

export const commandMenuFooterProps = {
  /** 替换内置的提示和动作名。 */
  hints: Array as PropType<readonly CommandMenuHint[]>,
};

export const commandMenuShortcutProps = {
  keys: { type: [String, Array] as PropType<string | readonly string[]>, required: true as const },
};

export type CommandMenuProps = ExtractPublicPropTypes<typeof commandMenuProps>;
export type CommandMenuDialogProps = ExtractPublicPropTypes<typeof commandMenuDialogProps>;
export type CommandMenuInputProps = ExtractPublicPropTypes<typeof commandMenuInputProps>;
export type CommandMenuTabsProps = ExtractPublicPropTypes<typeof commandMenuTabsProps>;
export type CommandMenuItemProps = ExtractPublicPropTypes<typeof commandMenuItemProps>;
export type CommandMenuFooterProps = ExtractPublicPropTypes<typeof commandMenuFooterProps>;
export type CommandMenuShortcutProps = ExtractPublicPropTypes<typeof commandMenuShortcutProps>;

export interface CommandMenuContext {
  id: string;
  items: () => readonly CommandMenuItemData[];
  sections: () => CommandMenuSection<CommandMenuItemData>[];
  /** 框里显示的文字。 */
  text: () => string;
  setDraft: (draft: string) => void;
  /** 高亮行的 `value`。 */
  active: () => string | null;
  /** 有页签行。 */
  tabs: () => boolean;
  setTabs: (tabs: boolean) => void;
  /** 在对话框里。 */
  inDialog: boolean;
  pick: (value: string) => void;
}

export const commandMenuKey: InjectionKey<CommandMenuContext> = Symbol("zx-command-menu");
/** 在 `CommandMenuDialog` 里时是它的关闭函数。 */
export const commandDialogKey: InjectionKey<() => void> = Symbol("zx-command-dialog");

export function useCommandMenu(): CommandMenuContext {
  const context = inject(commandMenuKey, null);
  if (!context) throw new Error("CommandMenu 的部件要放在 <CommandMenu> 里");
  return context;
}
