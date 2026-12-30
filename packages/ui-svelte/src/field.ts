import type { FieldErrorItem, FieldLegendVariant, FieldOptions, FieldOrientation } from "@zerx-ui/core/field";
import type {
  HTMLAttributes,
  HTMLFieldsetAttributes,
  HTMLLabelAttributes,
} from "svelte/elements";

export { default as Field } from "./Field.svelte";
export { default as FieldContent } from "./FieldContent.svelte";
export { default as FieldDescription } from "./FieldDescription.svelte";
export { default as FieldError } from "./FieldError.svelte";
export { default as FieldGroup } from "./FieldGroup.svelte";
export { default as FieldLabel } from "./FieldLabel.svelte";
export { default as FieldLegend } from "./FieldLegend.svelte";
export { default as FieldSeparator } from "./FieldSeparator.svelte";
export { default as FieldSet } from "./FieldSet.svelte";
export { default as FieldTitle } from "./FieldTitle.svelte";
export type { FieldLegendVariant, FieldOrientation };

export type FieldProps = HTMLAttributes<HTMLDivElement> & FieldOptions & { ref?: HTMLDivElement | null };
export type FieldSetProps = HTMLFieldsetAttributes & { ref?: HTMLFieldSetElement | null };
export type FieldLegendProps = HTMLAttributes<HTMLLegendElement> & {
  variant?: FieldLegendVariant;
  ref?: HTMLLegendElement | null;
};
export type FieldDivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };
export type FieldGroupProps = FieldDivProps;
export type FieldContentProps = FieldDivProps;
export type FieldTitleProps = FieldDivProps;
export type FieldSeparatorProps = FieldDivProps;
export type FieldLabelProps = HTMLLabelAttributes & { htmlFor?: string; ref?: HTMLLabelElement | null };
export type FieldDescriptionProps = HTMLAttributes<HTMLParagraphElement> & { ref?: HTMLParagraphElement | null };
/** `children` 传了就用它(哪怕渲染出来是空的),没有内容时用 `{#if}` 整个去掉。 */
export type FieldErrorProps = FieldDivProps & { errors?: ReadonlyArray<FieldErrorItem | undefined> };
