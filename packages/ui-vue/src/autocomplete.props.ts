import type { AutocompleteRows, AutocompleteSize } from "@zerx-ui/core/autocomplete";
import type { ListController, ListItemData } from "@zerx-ui/core/combobox";
import type { MenuAlign, MenuSide } from "@zerx-ui/core/menu";
import { inject, type Component, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";
import type { MenuRootState } from "./menu-root.ts";

/** `icon` 是组件(或 VNode)。 */
export type AutocompleteItemData = ListItemData<Component>;

export const autocompleteProps = {
  /** 建议数据。字符串同时作为值和标签。 */
  items: { type: Array as PropType<readonly (string | AutocompleteItemData)[]>, required: true as const },
  /** 受控的输入文字,可用 `v-model:value`。 */
  value: String,
  defaultValue: { type: String, default: "" },
  /** 替换内置的匹配与排序;`null` 原样显示 `items`。 */
  filter: Function as PropType<((item: AutocompleteItemData, query: string) => boolean) | null>,
  limit: Number,
  inlineComplete: { type: Boolean, default: true },
  loading: Boolean,
  disabled: Boolean,
  /** 受控的打开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
  size: String as PropType<AutocompleteSize>,
};

/** 图标走 `icon` 插槽;`class`、`style` 落在字段外层,其余落在输入框上。 */
export const autocompleteInputProps = {
  placeholder: String,
  error: Boolean,
  clearable: Boolean,
  disabled: Boolean,
};

export const autocompleteContentProps = {
  side: String as PropType<MenuSide>,
  align: String as PropType<MenuAlign>,
  sideOffset: Number,
  collisionBoundary: Object as PropType<Element | null>,
  collisionPadding: Number,
  avoidCollisions: { type: Boolean, default: undefined },
};

/** 图标走 `icon` 插槽。 */
export const autocompleteItemProps = {
  value: { type: String, required: true as const },
  disabled: Boolean,
};

export const autocompleteStatusProps = {
  /** 加载中显示,前面带小转圈;节点内容用 `loading-label` 插槽。 */
  loadingLabel: String,
  moreLabel: {
    type: Function as PropType<(hiddenCount: number) => string>,
    default: (hiddenCount: number) => `${hiddenCount} more`,
  },
};

export const autocompleteMatchProps = {
  text: { type: String, required: true as const },
  query: { type: String, required: true as const },
};

export type AutocompleteProps = ExtractPublicPropTypes<typeof autocompleteProps>;
export type AutocompleteInputProps = ExtractPublicPropTypes<typeof autocompleteInputProps>;
export type AutocompleteContentProps = ExtractPublicPropTypes<typeof autocompleteContentProps>;
export type AutocompleteItemProps = ExtractPublicPropTypes<typeof autocompleteItemProps>;
export type AutocompleteStatusProps = ExtractPublicPropTypes<typeof autocompleteStatusProps>;
export type AutocompleteMatchProps = ExtractPublicPropTypes<typeof autocompleteMatchProps>;

export interface AutocompleteContext {
  controller: ListController;
  root: MenuRootState;
  /** 弹层实际渲染着。 */
  shown: () => boolean;
  /** `AutocompleteEmpty` 显示内容。 */
  empty: () => boolean;
  loading: () => boolean;
  items: () => AutocompleteItemData[];
  value: () => string;
  setValue: (value: string) => void;
  /** 框里显示的文字(输入法组合中的文字也算)。 */
  text: () => string;
  setDraft: (draft: string | null) => void;
  completion: () => string | null;
  rows: () => AutocompleteRows<Component>;
}

export const autocompleteKey: InjectionKey<AutocompleteContext> = Symbol("zx-autocomplete");

export function useAutocomplete(): AutocompleteContext {
  const context = inject(autocompleteKey, null);
  if (!context) throw new Error("Autocomplete 的部件要放在 <Autocomplete> 里");
  return context;
}
