import type { ComboboxRows, ComboboxSize, ComboboxVariant, ListController, ListItemData } from "@zerx-ui/core/combobox";
import type { MenuAlign, MenuSide } from "@zerx-ui/core/menu";
import { inject, type Component, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";
import type { MenuRootState } from "./menu-root.ts";

/** `icon` 是组件(或 VNode)。 */
export type ComboboxItemData = ListItemData<Component>;

export const comboboxProps = {
  /** 选项数据。字符串同时作为值和标签。 */
  items: { type: Array as PropType<readonly (string | ComboboxItemData)[]>, required: true as const },
  multiple: Boolean,
  /** 受控的选中值,多选时为数组;可用 `v-model:value`。 */
  value: [String, Array] as PropType<string | string[]>,
  defaultValue: [String, Array] as PropType<string | string[]>,
  /** 受控的打开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
  /** 替换默认的不区分大小写包含匹配。 */
  filter: Function as PropType<(item: ComboboxItemData, query: string) => boolean>,
  /** 没有完全匹配时提供新建行;把新项加入数据并返回即选中它。 */
  onCreate: Function as PropType<(query: string) => ComboboxItemData | void>,
  createLabel: Function as PropType<(query: string) => string>,
  /** 仅多选:已选项从列表移除。 */
  hideSelected: Boolean,
  disabled: Boolean,
  name: String,
  required: Boolean,
  size: String as PropType<ComboboxSize>,
};

/** `ComboboxInput` 与 `ComboboxChips`。图标走 `icon` 插槽;`class`、`style` 落在字段外层,其余落在输入框上。 */
export const comboboxFieldProps = {
  variant: String as PropType<ComboboxVariant>,
  placeholder: String,
  error: String,
  clearable: Boolean,
  size: String as PropType<ComboboxSize>,
  disabled: Boolean,
};

export const comboboxContentProps = {
  side: String as PropType<MenuSide>,
  align: String as PropType<MenuAlign>,
  sideOffset: Number,
  collisionBoundary: Object as PropType<Element | null>,
  collisionPadding: Number,
};

/** 图标走 `icon` 插槽。 */
export const comboboxItemProps = {
  value: { type: String, required: true as const },
  disabled: Boolean,
};

export const comboboxEmptyProps = {
  /** `hideSelected` 把列表移空时改显示它;节点内容用 `all-selected` 插槽。 */
  allSelected: String,
};

export type ComboboxProps = ExtractPublicPropTypes<typeof comboboxProps>;
export type ComboboxInputProps = ExtractPublicPropTypes<typeof comboboxFieldProps>;
export type ComboboxChipsProps = ExtractPublicPropTypes<typeof comboboxFieldProps>;
export type ComboboxContentProps = ExtractPublicPropTypes<typeof comboboxContentProps>;
export type ComboboxItemProps = ExtractPublicPropTypes<typeof comboboxItemProps>;
export type ComboboxEmptyProps = ExtractPublicPropTypes<typeof comboboxEmptyProps>;

export interface ComboboxContext {
  controller: ListController;
  root: MenuRootState;
  items: () => ComboboxItemData[];
  multiple: () => boolean;
  selected: () => string[];
  setSelected: (selected: string[]) => void;
  initial: string[];
  /** 正在改的框内文字;`null` 显示选中项标签。 */
  draft: () => string | null;
  setDraft: (draft: string | null) => void;
  query: () => string;
  setQuery: (query: string) => void;
  filter: () => ((item: ComboboxItemData, query: string) => boolean) | undefined;
  onCreate: () => ((query: string) => ComboboxItemData | void) | undefined;
  createLabel: (query: string) => string;
  hideSelected: () => boolean;
  name: () => string | undefined;
  required: () => boolean;
}

export const comboboxKey: InjectionKey<ComboboxContext> = Symbol("zx-combobox");
/** 弹层里要画的行(退场期间保持不变)。 */
export const comboboxRowsKey: InjectionKey<() => ComboboxRows<Component>> = Symbol("zx-combobox-rows");

export function useCombobox(): ComboboxContext {
  const context = inject(comboboxKey, null);
  if (!context) throw new Error("Combobox 的部件要放在 <Combobox> 里");
  return context;
}

export function useComboboxRows(): () => ComboboxRows<Component> {
  const rows = inject(comboboxRowsKey, null);
  if (!rows) throw new Error("Combobox 的行和空状态要放在 <ComboboxContent> 里");
  return rows;
}

export function labelOf(items: readonly ComboboxItemData[], value: string): string {
  return items.find((item) => item.value === value)?.label ?? value;
}
