import type { RadioGroupSize } from "@zerx-ui/core/radio-group";
import type { ExtractPublicPropTypes, InjectionKey, PropType } from "vue";

export const radioGroupProps = {
  /** 受控的选中项,可用 `v-model:value`。 */
  value: String,
  defaultValue: String,
  size: String as PropType<RadioGroupSize>,
  name: String,
  required: Boolean,
  ariaLabel: String,
};

export const radioItemProps = {
  value: { type: String, required: true as const },
  label: { type: String, required: true as const },
};

export type RadioGroupProps = ExtractPublicPropTypes<typeof radioGroupProps>;
export type RadioItemProps = ExtractPublicPropTypes<typeof radioItemProps>;

export interface RadioGroupContext {
  value: () => string | undefined;
  /** 没有表单字段时不渲染原生 radio。 */
  name: () => string | undefined;
  required: () => boolean;
}

export const radioGroupKey: InjectionKey<RadioGroupContext> = Symbol("zx-radio-group");
