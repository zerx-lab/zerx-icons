import type { ToolbarGroupOptions, ToolbarGroupType, ToolbarOptions, ToolbarOrientation, ToolbarToggleOptions } from "@zerx-ui/core/toolbar";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";
import type { ChildProps } from "./adapter.svelte";
import type { ButtonProps } from "./button";

export { default as Toolbar } from "./Toolbar.svelte";
export { default as ToolbarButton } from "./ToolbarButton.svelte";
export { default as ToolbarGroup } from "./ToolbarGroup.svelte";
export { default as ToolbarSeparator } from "./ToolbarSeparator.svelte";
export { default as ToolbarToggle } from "./ToolbarToggle.svelte";
export type { ToolbarGroupType, ToolbarOrientation, ToolbarVariant } from "@zerx-ui/core/toolbar";

type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type ToolbarProps = DivProps & ToolbarOptions;

export type ToolbarButtonProps = Omit<ButtonProps, "size" | "variant" | "label" | "href" | "external"> & {
  /** 给了即为图标按钮:可访问名称与 tooltip,children 放图标。 */
  label?: string;
  /** 用自己的元素(如链接)当工具栏项:展开第一个参数,里面渲染第二个参数,文字或图标仍写在 children。 */
  child?: Snippet<[ChildProps, Snippet]>;
};

export type ToolbarToggleProps = Omit<ToolbarButtonProps, "value" | "child" | "active"> & ToolbarToggleOptions;

export type ToolbarGroupProps = DivProps & ToolbarGroupOptions;

export type ToolbarSeparatorProps = DivProps;

export interface ToolbarContext {
  readonly orientation: ToolbarOrientation;
  readonly tooltipSide: NonNullable<ToolbarOptions["tooltipSide"]>;
}

export interface ToolbarGroupValue {
  readonly type: ToolbarGroupType;
  readonly values: readonly string[];
  toggle: (value: string) => void;
}
