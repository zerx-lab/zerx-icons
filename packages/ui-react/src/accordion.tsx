import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/accordion.css";
import {
  accordionAttrs,
  accordionBehavior,
  accordionEmit,
  accordionIds,
  accordionItemAttrs,
  accordionPanelAttrs,
  accordionPanelBehavior,
  accordionToggle,
  accordionTriggerAttrs,
  accordionValues,
  type AccordionGroupOptions,
  type AccordionHighlight,
  type AccordionIds,
  type AccordionItemOptions,
  type AccordionOptions,
} from "@zerx-ui/core/accordion";
import { cx } from "@zerx-ui/core/attrs";
import { chevronRight } from "@zerx-ui/core/glyphs";
import {
  createContext,
  useContext,
  useId,
  type ComponentPropsWithRef,
  type MouseEvent,
  type ReactNode,
} from "react";
import { reactProps, useBehavior, useControllable, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";

export type { AccordionHighlight, AccordionSize, AccordionType } from "@zerx-ui/core/accordion";

interface RootValue {
  open: readonly string[];
  toggle: (value: string) => void;
  /** 分组时各行的着色方式由组决定。 */
  highlight: AccordionHighlight | undefined;
}

interface ItemValue {
  value: string;
  open: boolean;
  disabled: boolean;
  ids: AccordionIds;
}

const RootContext = createContext<RootValue | null>(null);
const ItemContext = createContext<ItemValue | null>(null);

function useItem(): ItemValue {
  const item = useContext(ItemContext);
  if (!item) throw new Error("AccordionTrigger 与 AccordionContent 要放在 <AccordionItem> 里");
  return item;
}

export type AccordionProps = Omit<ComponentPropsWithRef<"div">, "defaultValue" | "onChange"> & AccordionOptions;

export type AccordionGroupProps = Omit<ComponentPropsWithRef<"div">, "defaultValue" | "onChange"> & AccordionGroupOptions;

function Root({
  group,
  highlight,
  type = "single",
  collapsible,
  value,
  defaultValue,
  onValueChange,
  size,
  className,
  children,
  ref,
  ...props
}: AccordionGroupProps & { group: boolean }): ReactNode {
  const [open, setOpen] = useControllable<readonly string[]>(
    value === undefined ? undefined : accordionValues(value),
    accordionValues(defaultValue),
    (next) => onValueChange?.(accordionEmit(next, type)),
  );
  const [behaviorRef] = useBehavior(accordionBehavior, { group });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(accordionAttrs({ group, size }));
  const context: RootValue = {
    open,
    highlight: group ? (highlight ?? "item") : undefined,
    toggle: (item) => {
      const next = accordionToggle(open, item, { type, collapsible });
      if (next) setOpen(next);
    },
  };

  return (
    <RootContext value={context}>
      <div {...props} {...attrs} className={cx(attrs.className, className)} ref={rootRef}>
        {group && (
          <>
            <div data-part="highlight" aria-hidden="true" />
            <div data-part="focus-ring" aria-hidden="true" />
          </>
        )}
        {children}
      </div>
    </RootContext>
  );
}

export function Accordion(props: AccordionProps): ReactNode {
  return <Root {...props} group={false} />;
}

export function AccordionGroup(props: AccordionGroupProps): ReactNode {
  return <Root {...props} group />;
}

export type AccordionItemProps = ComponentPropsWithRef<"div"> & AccordionItemOptions;

export function AccordionItem({ value, disabled = false, highlight, className, children, ...props }: AccordionItemProps): ReactNode {
  const root = useContext(RootContext);
  if (!root) throw new Error("AccordionItem 要放在 <Accordion> 或 <AccordionGroup> 里");
  const ids = accordionIds(useId());
  const open = root.open.includes(value);
  const attrs = reactProps(accordionItemAttrs({ value, open, disabled, highlight: root.highlight ?? highlight }));
  return (
    <ItemContext value={{ value, open, disabled, ids }}>
      <div {...props} {...attrs} className={className}>
        <div data-part="tint" aria-hidden="true" />
        {children}
      </div>
    </ItemContext>
  );
}

export type AccordionTriggerProps = ComponentPropsWithRef<"button">;

export function AccordionTrigger({ className, children, onClick, ...props }: AccordionTriggerProps): ReactNode {
  const root = useContext(RootContext);
  const { value, open, disabled, ids } = useItem();
  function handleClick(event: MouseEvent<HTMLButtonElement>): void {
    onClick?.(event);
    if (!event.defaultPrevented && !disabled) root?.toggle(value);
  }
  return (
    <h3 data-part="header">
      <button {...props} {...reactProps(accordionTriggerAttrs({ ids, open, disabled }))} className={className} onClick={handleClick}>
        <span data-part="label">
          <span aria-hidden="true">{children}</span>
          <span>{children}</span>
        </span>
        <span data-part="chevron" aria-hidden="true">
          <Icon glyph={chevronRight} />
        </span>
      </button>
    </h3>
  );
}

export type AccordionContentProps = ComponentPropsWithRef<"div">;

export function AccordionContent({ className, children, ref, ...props }: AccordionContentProps): ReactNode {
  const { open, ids } = useItem();
  const [behaviorRef] = useBehavior(accordionPanelBehavior, { open });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  return (
    <div {...props} {...reactProps(accordionPanelAttrs({ ids }))} ref={rootRef}>
      <div data-part="collapse-content">
        <div data-part="body" className={className}>
          {children}
        </div>
      </div>
    </div>
  );
}
