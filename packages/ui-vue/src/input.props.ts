import type { InputSize } from "@zerx-ui/core/input";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const inputProps = {
  /** 受控值,可用 `v-model:value`;file 类型不用。 */
  value: String,
  defaultValue: String,
  type: { type: String, default: "text" },
  /** 不传时跟随外层的尺寸设置。 */
  size: String as PropType<InputSize>,
  invalid: Boolean,
  disabled: Boolean,
  readOnly: Boolean,
  ariaLabel: String,
};

/** 其余原生属性(`placeholder`、`name` 等)落到 input 上。 */
export type InputProps = ExtractPublicPropTypes<typeof inputProps>;
