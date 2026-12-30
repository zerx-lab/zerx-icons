import type { InputSize } from "@zerx-ui/core/input";
import type { ExtractPublicPropTypes, InjectionKey, PropType } from "vue";

export const inputGroupProps = {
  /** 把组内所有字段固定到同一尺寸档。 */
  size: String as PropType<InputSize>,
};

export const inputFieldProps = {
  label: { type: String, required: true as const },
  /** 视觉上隐藏标签,仍保留给辅助技术。 */
  labelHidden: Boolean,
  /** 受控值,可用 `v-model:value`。 */
  value: String,
  defaultValue: String,
  /** 非空时字段视为无效。 */
  error: String,
  disabled: Boolean,
  readOnly: Boolean,
  type: { type: String, default: "text" },
  id: String,
};

export type InputGroupProps = ExtractPublicPropTypes<typeof inputGroupProps>;
/** 其余原生属性落到 input 上,`class` 落在字段外层。 */
export type InputFieldProps = ExtractPublicPropTypes<typeof inputFieldProps>;

/** `InputField` 用它确认自己在组里。 */
export const inputGroupKey: InjectionKey<true> = Symbol("zx-input-group");
