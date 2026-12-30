import type { CheckboxSize } from "@zerx-ui/core/checkbox";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const checkboxProps = {
  /** 受控的选中状态,可用 `v-model:checked`。 */
  checked: { type: Boolean, default: undefined },
  defaultChecked: Boolean,
  indeterminate: Boolean,
  disabled: Boolean,
  invalid: Boolean,
  size: String as PropType<CheckboxSize>,
  id: String,
  name: String,
  value: { type: String, default: "on" },
  required: Boolean,
  ariaLabel: String,
};

/** 其余原生属性落到按钮上。 */
export type CheckboxProps = ExtractPublicPropTypes<typeof checkboxProps>;
