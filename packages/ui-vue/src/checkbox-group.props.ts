import type { CheckboxSize } from "@zerx-ui/core/checkbox";
import type { ExtractPublicPropTypes, InjectionKey, PropType } from "vue";

export const checkboxGroupProps = {
  /** 受控的已选项,可用 `v-model:value`。 */
  value: Array as PropType<string[]>,
  defaultValue: { type: Array as PropType<string[]>, default: (): string[] => [] },
  size: String as PropType<CheckboxSize>,
  ariaLabel: String,
};

export const checkboxItemProps = {
  value: { type: String, required: true as const },
  label: { type: String, required: true as const },
};

export type CheckboxGroupProps = ExtractPublicPropTypes<typeof checkboxGroupProps>;
export type CheckboxItemProps = ExtractPublicPropTypes<typeof checkboxItemProps>;

/** 组里当前选中的值。 */
export const checkboxGroupKey: InjectionKey<() => readonly string[]> = Symbol("zx-checkbox-group");
