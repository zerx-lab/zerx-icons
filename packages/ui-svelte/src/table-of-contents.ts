import type { TocItem, TocSide } from "@zerx-ui/core/table-of-contents";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export * from "./headings.svelte";
export { default as TableOfContents } from "./TableOfContents.svelte";
export { default as TableOfContentsAnchor } from "./TableOfContentsAnchor.svelte";
export type { TocSide as TableOfContentsSide } from "@zerx-ui/core/table-of-contents";

export type TableOfContentsItem = TocItem<string | Snippet>;

export interface TableOfContentsProps extends Omit<HTMLAttributes<HTMLElement>, "children"> {
  items: readonly TableOfContentsItem[];
  side?: TocSide;
  activeId?: string | null;
  onActiveChange?: (id: string | null) => void;
  label?: string;
  ref?: HTMLElement | null;
}

export type TableOfContentsAnchorProps = HTMLAttributes<HTMLDivElement> & { id: string; ref?: HTMLDivElement | null };
