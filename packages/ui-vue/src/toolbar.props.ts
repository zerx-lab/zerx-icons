import type { ToolbarGroupType, ToolbarOptions, ToolbarOrientation, ToolbarVariant } from "@zerx-ui/core/toolbar";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export type ToolbarTooltipSide = NonNullable<ToolbarOptions["tooltipSide"]>;

export const toolbarProps = {
  label: String,
  orientation: { type: String as PropType<ToolbarOrientation>, default: "horizontal" },
  loop: { type: Boolean, default: true },
  variant: String as PropType<ToolbarVariant>,
  size: String as PropType<ToolbarOptions["size"]>,
  /** 默认横向 `top`、纵向 `right`。 */
  tooltipSide: String as PropType<ToolbarTooltipSide>,
};

/** 图标按钮(给了 `label`)的图标走默认插槽;文字按钮另有 `leadingIcon` 插槽。 */
export const toolbarButtonProps = {
  /** 给了即为图标按钮:可访问名称与 tooltip。 */
  label: String,
  shortcut: [String, Array] as PropType<string | readonly string[]>,
  asChild: Boolean,
  loading: Boolean,
  disabled: Boolean,
  active: Boolean,
};

export const toolbarToggleProps = {
  /** 受控的按下状态,可用 `v-model:pressed`。 */
  pressed: { type: Boolean, default: undefined },
  defaultPressed: Boolean,
  /** 在带 `type` 的 `ToolbarGroup` 里由组管理。 */
  value: String,
  label: String,
  shortcut: [String, Array] as PropType<string | readonly string[]>,
  loading: Boolean,
  disabled: Boolean,
};

export const toolbarGroupProps = {
  type: String as PropType<ToolbarGroupType>,
  /** 受控的选中项,可用 `v-model:value`。 */
  value: [String, Array] as PropType<string | readonly string[]>,
  defaultValue: [String, Array] as PropType<string | readonly string[]>,
  label: String,
};

export type ToolbarProps = ExtractPublicPropTypes<typeof toolbarProps>;
export type ToolbarButtonProps = ExtractPublicPropTypes<typeof toolbarButtonProps>;
export type ToolbarToggleProps = ExtractPublicPropTypes<typeof toolbarToggleProps>;
export type ToolbarGroupProps = ExtractPublicPropTypes<typeof toolbarGroupProps>;

export interface ToolbarContext {
  orientation: () => ToolbarOrientation;
  tooltipSide: () => ToolbarTooltipSide;
}

export interface ToolbarGroupContext {
  /** `undefined`:组里的开关各管各的。 */
  type: () => ToolbarGroupType | undefined;
  values: () => readonly string[];
  toggle: (value: string) => void;
}

export const toolbarKey: InjectionKey<ToolbarContext> = Symbol("zx-toolbar");
export const toolbarGroupKey: InjectionKey<ToolbarGroupContext> = Symbol("zx-toolbar-group");

export function useToolbar(): ToolbarContext {
  return inject(toolbarKey, { orientation: () => "horizontal", tooltipSide: () => "top" });
}
