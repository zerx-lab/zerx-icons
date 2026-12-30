import type { ComboboxSize, ComboboxVariant, ListItemData } from "@zerx-ui/core/combobox";
import type { MenuPopupOptions } from "@zerx-ui/core/menu";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLInputAttributes } from "svelte/elements";

export { default as Combobox } from "./Combobox.svelte";
export { default as ComboboxChips } from "./ComboboxChips.svelte";
export { default as ComboboxContent } from "./ComboboxContent.svelte";
export { default as ComboboxEmpty } from "./ComboboxEmpty.svelte";
export { default as ComboboxInput } from "./ComboboxInput.svelte";
export { default as ComboboxItem } from "./ComboboxItem.svelte";
export { default as ComboboxList } from "./ComboboxList.svelte";
export type { ComboboxSize, ComboboxVariant };

export type ComboboxItemData = ListItemData<Snippet>;

/** 只渲染一个 `<div>` 的部件。 */
type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export interface ComboboxProps {
  items: readonly (string | ComboboxItemData)[];
  multiple?: boolean;
  value?: string | string[];
  defaultValue?: string | string[];
  onValueChange?: (value: string | string[]) => void;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  filter?: (item: ComboboxItemData, query: string) => boolean;
  onCreate?: ((query: string) => ComboboxItemData | void) | undefined;
  createLabel?: (query: string) => string;
  hideSelected?: boolean;
  disabled?: boolean;
  name?: string;
  required?: boolean;
  size?: ComboboxSize;
  children?: Snippet;
}

export type ComboboxInputProps = Omit<HTMLInputAttributes, "value" | "defaultValue" | "size" | "type" | "children"> & {
  variant?: ComboboxVariant;
  icon?: Snippet | undefined;
  error?: string | undefined;
  clearable?: boolean;
  size?: ComboboxSize;
  ref?: HTMLInputElement | null;
};

export type ComboboxChipsProps = ComboboxInputProps;

export type ComboboxContentProps = DivProps &
  Pick<MenuPopupOptions, "side" | "align" | "sideOffset" | "collisionBoundary" | "collisionPadding">;

export type ComboboxListProps = Omit<DivProps, "children"> & {
  renderItem?: Snippet<[ComboboxItemData]>;
};

export type ComboboxItemProps = DivProps & {
  value: string;
  icon?: Snippet | undefined;
  disabled?: boolean;
};

export type ComboboxEmptyProps = DivProps & {
  /** `hideSelected` 把列表移空时改显示它。 */
  allSelected?: string | Snippet;
};
