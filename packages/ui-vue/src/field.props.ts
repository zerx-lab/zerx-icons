import type { FieldErrorItem, FieldLegendVariant, FieldOrientation } from "@zerx-ui/core/field";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const fieldProps = {
  orientation: String as PropType<FieldOrientation>,
  /** 标签变红;控件上也要设 `invalid`。 */
  invalid: Boolean,
  /** 给字段命名并设为分组,用于含多个控件的字段。 */
  ariaLabel: String,
  ariaLabelledby: String,
};

export const fieldLegendProps = {
  variant: String as PropType<FieldLegendVariant>,
};

export const fieldLabelProps = {
  htmlFor: String,
};

/** `FieldDescription` 的 `id`;不传自动生成。 */
export const fieldDescriptionProps = {
  id: String,
};

export const fieldErrorProps = {
  errors: Array as PropType<ReadonlyArray<FieldErrorItem | undefined>>,
  id: String,
};

export type FieldProps = ExtractPublicPropTypes<typeof fieldProps>;
export type FieldLegendProps = ExtractPublicPropTypes<typeof fieldLegendProps>;
export type FieldLabelProps = ExtractPublicPropTypes<typeof fieldLabelProps>;
export type FieldDescriptionProps = ExtractPublicPropTypes<typeof fieldDescriptionProps>;
export type FieldErrorProps = ExtractPublicPropTypes<typeof fieldErrorProps>;
