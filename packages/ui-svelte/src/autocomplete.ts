import type { AutocompleteSize } from "@zerx-ui/core/autocomplete";
import type { ListItemData } from "@zerx-ui/core/combobox";
import type { MenuPopupOptions } from "@zerx-ui/core/menu";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLInputAttributes } from "svelte/elements";

export { default as Autocomplete } from "./Autocomplete.svelte";
export { default as AutocompleteContent } from "./AutocompleteContent.svelte";
export { default as AutocompleteEmpty } from "./AutocompleteEmpty.svelte";
export { default as AutocompleteInput } from "./AutocompleteInput.svelte";
export { default as AutocompleteItem } from "./AutocompleteItem.svelte";
export { default as AutocompleteList } from "./AutocompleteList.svelte";
export { default as AutocompleteMatch } from "./AutocompleteMatch.svelte";
export { default as AutocompleteStatus } from "./AutocompleteStatus.svelte";
export type { AutocompleteSize };

export type AutocompleteItemData = ListItemData<Snippet>;

/** 只渲染一个 `<div>` 的部件。 */
type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export interface AutocompleteProps {
  items: readonly (string | AutocompleteItemData)[];
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string) => void;
  /** `null` 原样显示 `items`。 */
  filter?: ((item: AutocompleteItemData, query: string) => boolean) | null;
  limit?: number;
  inlineComplete?: boolean;
  loading?: boolean;
  disabled?: boolean;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  size?: AutocompleteSize;
  children?: Snippet;
}

export type AutocompleteInputProps = Omit<
  HTMLInputAttributes,
  "value" | "defaultValue" | "size" | "type" | "children"
> & {
  icon?: Snippet | undefined;
  error?: boolean;
  clearable?: boolean;
  ref?: HTMLInputElement | null;
};

export type AutocompleteContentProps = DivProps &
  Pick<
    MenuPopupOptions,
    "side" | "align" | "sideOffset" | "collisionBoundary" | "collisionPadding" | "avoidCollisions"
  >;

export type AutocompleteListProps = Omit<DivProps, "children"> & {
  renderItem?: Snippet<[AutocompleteItemData]>;
};

export type AutocompleteItemProps = DivProps & {
  value: string;
  icon?: Snippet | undefined;
  disabled?: boolean;
};

export type AutocompleteEmptyProps = DivProps;

export type AutocompleteStatusProps = DivProps & {
  /** 加载中显示,前面带小转圈。 */
  loadingLabel?: string | Snippet;
  moreLabel?: (hiddenCount: number) => string;
};

export interface AutocompleteMatchProps {
  text: string;
  query: string;
}
