import type { SwitchSize } from "@zerx-ui/core/switch";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const switchProps = {
  label: { type: String, required: true as const },
  /** 受控的开关状态,可用 `v-model:checked`。 */
  checked: { type: Boolean, default: undefined },
  defaultChecked: Boolean,
  disabled: Boolean,
  size: String as PropType<SwitchSize>,
};

export type SwitchProps = ExtractPublicPropTypes<typeof switchProps>;
