import type { InputSize } from "@zerx-ui/core/input";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const textareaProps = {
  /** 受控值,可用 `v-model:value`。 */
  value: String,
  defaultValue: String,
  /** 不传时跟随外层的尺寸设置。 */
  size: String as PropType<InputSize>,
  invalid: Boolean,
  readOnly: Boolean,
  ariaLabel: String,
};

/** 其余原生属性(`placeholder`、`disabled` 等)落到 textarea 上。 */
export type TextareaProps = ExtractPublicPropTypes<typeof textareaProps>;
