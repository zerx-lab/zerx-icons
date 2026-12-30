import type { AccordionGroupOptions, AccordionHighlight, AccordionIds, AccordionItemOptions, AccordionOptions } from "@zerx-ui/core/accordion";
import type { Snippet } from "svelte";
import type { HTMLAttributes, HTMLButtonAttributes } from "svelte/elements";

export { default as Accordion } from "./Accordion.svelte";
export { default as AccordionContent } from "./AccordionContent.svelte";
export { default as AccordionGroup } from "./AccordionGroup.svelte";
export { default as AccordionItem } from "./AccordionItem.svelte";
export { default as AccordionTrigger } from "./AccordionTrigger.svelte";
export type { AccordionHighlight, AccordionSize, AccordionType } from "@zerx-ui/core/accordion";

type DivProps = HTMLAttributes<HTMLDivElement> & { ref?: HTMLDivElement | null };

export type AccordionProps = Omit<DivProps, "onchange"> & AccordionOptions;
export type AccordionGroupProps = Omit<DivProps, "onchange"> & AccordionGroupOptions;
export type AccordionItemProps = DivProps & AccordionItemOptions;
export type AccordionTriggerProps = HTMLButtonAttributes & { ref?: HTMLButtonElement | null; children?: Snippet };
export type AccordionContentProps = DivProps;

/** `Accordion` / `AccordionGroup` 给各项的上下文。 */
export interface AccordionContext {
  readonly open: readonly string[];
  toggle: (value: string) => void;
  /** 分组时各行的着色方式由组决定。 */
  readonly highlight: AccordionHighlight | undefined;
}

export interface AccordionItemContext {
  readonly value: string;
  readonly open: boolean;
  readonly disabled: boolean;
  readonly ids: AccordionIds;
}
