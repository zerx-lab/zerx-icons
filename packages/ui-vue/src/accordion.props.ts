import type {
  AccordionHighlight,
  AccordionIds,
  AccordionSize,
  AccordionType,
} from "@zerx-ui/core/accordion";
import { inject, type ExtractPublicPropTypes, type InjectionKey, type PropType } from "vue";

export const accordionProps = {
  type: { type: String as PropType<AccordionType>, default: "single" },
  collapsible: { type: Boolean, default: true },
  /** 受控的展开项,可用 `v-model:value`。 */
  value: [String, Array] as PropType<string | readonly string[]>,
  defaultValue: [String, Array] as PropType<string | readonly string[]>,
  size: String as PropType<AccordionSize>,
};

export const accordionGroupProps = {
  ...accordionProps,
  /** 默认 `item`。 */
  highlight: String as PropType<AccordionHighlight>,
};

export const accordionItemProps = {
  value: { type: String, required: true as const },
  disabled: Boolean,
  /** 默认 `item`;只在独立使用时生效。 */
  highlight: String as PropType<AccordionHighlight>,
};

export type AccordionProps = ExtractPublicPropTypes<typeof accordionProps>;
export type AccordionGroupProps = ExtractPublicPropTypes<typeof accordionGroupProps>;
export type AccordionItemProps = ExtractPublicPropTypes<typeof accordionItemProps>;

export interface AccordionContext {
  open: () => readonly string[];
  toggle: (value: string) => void;
  /** 分组时各行的着色方式由组决定。 */
  highlight: () => AccordionHighlight | undefined;
}

export interface AccordionItemContext {
  value: () => string;
  open: () => boolean;
  disabled: () => boolean;
  ids: AccordionIds;
}

export const accordionKey: InjectionKey<AccordionContext> = Symbol("zx-accordion");
export const accordionItemKey: InjectionKey<AccordionItemContext> = Symbol("zx-accordion-item");

export function useAccordionItem(): AccordionItemContext {
  const item = inject(accordionItemKey, null);
  if (!item) throw new Error("AccordionTrigger 与 AccordionContent 要放在 <AccordionItem> 里");
  return item;
}
