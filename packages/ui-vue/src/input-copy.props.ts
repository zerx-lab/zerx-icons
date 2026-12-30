import type { InputSize } from "@zerx-ui/core/input";
import type { InputCopyAlign, InputCopyVariant } from "@zerx-ui/core/input-copy";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const inputCopyProps = {
  /** 展示并复制的文本。 */
  value: { type: String, required: true as const },
  label: String,
  variant: { type: String as PropType<InputCopyVariant>, default: "icon" },
  /** 复制操作放在行的哪一端。 */
  align: { type: String as PropType<InputCopyAlign>, default: "right" },
  size: String as PropType<InputSize>,
  disabled: Boolean,
};

export type InputCopyProps = ExtractPublicPropTypes<typeof inputCopyProps>;
