import type { SelectItemData, SelectSize, SelectVariant } from "@zerx-ui/core/select";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType, type Slot } from "vue";
import type { MenuRootState } from "./menu-root.ts";

export const selectProps = {
  /** 受控的选中值,可用 `v-model:value`。 */
  value: String,
  defaultValue: { type: String, default: "" },
  /** 受控的打开状态,可用 `v-model:open`。 */
  open: { type: Boolean, default: undefined },
  defaultOpen: Boolean,
  disabled: Boolean,
  name: String,
  required: Boolean,
  size: String as PropType<SelectSize>,
};

/** 图标走 `icon` 插槽;透传的 `class`、`style` 落在字段外层,其余落在按钮上。 */
export const selectTriggerProps = {
  variant: String as PropType<SelectVariant>,
  placeholder: String,
  error: String,
  disabled: Boolean,
};

/** 图标走 `icon` 插槽。 */
export const selectItemProps = {
  value: { type: String, required: true as const },
  label: { type: String, required: true as const },
  disabled: Boolean,
};

export type SelectProps = ExtractPublicPropTypes<typeof selectProps>;
export type SelectTriggerProps = ExtractPublicPropTypes<typeof selectTriggerProps>;
export type SelectItemProps = ExtractPublicPropTypes<typeof selectItemProps>;

export interface SelectContext {
  root: MenuRootState;
  value: () => string;
  setValue: (value: string) => void;
  initial: string;
  /** 弹层没打开过也要有全部选项:从插槽的节点树里读。 */
  items: () => SelectItemData<Slot>[];
  name: () => string | undefined;
  required: () => boolean;
}

export const selectKey: InjectionKey<SelectContext> = Symbol("zx-select");
/** 分组标题的 id:分组给,标题用。 */
export const selectGroupKey: InjectionKey<string> = Symbol("zx-select-group");

export function useSelect(): SelectContext {
  const context = inject(selectKey, null);
  if (!context) throw new Error("Select 的部件要放在 <Select> 里");
  return context;
}
