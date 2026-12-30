import { cx } from "@zerx-ui/core/attrs";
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
import { chevronRight } from "@zerx-ui/core/glyphs";
import { createContext, createUniqueId, Show, splitProps, useContext, type Accessor, type JSX } from "solid-js";
import { callHandler, createBehavior, createControllable, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/accordion.css";

export type { AccordionHighlight, AccordionSize, AccordionType } from "@zerx-ui/core/accordion";

interface RootValue {
  open: Accessor<readonly string[]>;
  toggle: (value: string) => void;
  /** 分组时各行的着色方式由组决定。 */
  highlight: Accessor<AccordionHighlight | undefined>;
}

interface ItemValue {
  value: Accessor<string>;
  open: Accessor<boolean>;
  disabled: Accessor<boolean>;
  ids: AccordionIds;
}

const RootContext = createContext<RootValue>();
const ItemContext = createContext<ItemValue>();

function useItem(): ItemValue {
  const item = useContext(ItemContext);
  if (!item) throw new Error("AccordionTrigger 与 AccordionContent 要放在 <AccordionItem> 里");
  return item;
}

export type AccordionProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onChange"> & AccordionOptions;

export type AccordionGroupProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "onChange"> & AccordionGroupOptions;

function Root(props: AccordionGroupProps & { group: boolean }): JSX.Element {
  const [local, rest] = splitProps(props, [
    "group",
    "highlight",
    "type",
    "collapsible",
    "value",
    "defaultValue",
    "onValueChange",
    "size",
    "class",
    "children",
    "ref",
  ]);
  const [open, setOpen] = createControllable<readonly string[]>(
    () => (local.value === undefined ? undefined : accordionValues(local.value)),
    accordionValues(local.defaultValue),
    (next) => local.onValueChange?.(accordionEmit(next, local.type)),
  );
  const context: RootValue = {
    open,
    highlight: () => (local.group ? (local.highlight ?? "item") : undefined),
    toggle: (value) => {
      const next = accordionToggle(open(), value, { type: local.type, collapsible: local.collapsible });
      if (next) setOpen(next);
    },
  };
  const behavior = createBehavior(accordionBehavior, () => ({ group: local.group }));

  return (
    <RootContext.Provider value={context}>
      <div
        {...rest}
        {...domAttrs(accordionAttrs({ group: local.group, size: local.size }))}
        class={cx("zx-accordion", local.class)}
        ref={mergeRefs(behavior.ref, local.ref)}
      >
        <Show when={local.group}>
          <div data-part="highlight" aria-hidden="true" />
          <div data-part="focus-ring" aria-hidden="true" />
        </Show>
        {local.children}
      </div>
    </RootContext.Provider>
  );
}

export function Accordion(props: AccordionProps): JSX.Element {
  return <Root {...props} group={false} />;
}

export function AccordionGroup(props: AccordionGroupProps): JSX.Element {
  return <Root {...props} group />;
}

export type AccordionItemProps = JSX.HTMLAttributes<HTMLDivElement> & AccordionItemOptions;

export function AccordionItem(props: AccordionItemProps): JSX.Element {
  const root = useContext(RootContext);
  if (!root) throw new Error("AccordionItem 要放在 <Accordion> 或 <AccordionGroup> 里");
  const [local, rest] = splitProps(props, ["value", "disabled", "highlight", "class", "children"]);
  const item: ItemValue = {
    value: () => local.value,
    open: () => root.open().includes(local.value),
    disabled: () => local.disabled ?? false,
    ids: accordionIds(createUniqueId()),
  };
  return (
    <ItemContext.Provider value={item}>
      <div
        {...rest}
        {...domAttrs(
          accordionItemAttrs({
            value: local.value,
            open: item.open(),
            disabled: item.disabled(),
            highlight: root.highlight() ?? local.highlight,
          }),
        )}
        class={local.class}
      >
        <div data-part="tint" aria-hidden="true" />
        {local.children}
      </div>
    </ItemContext.Provider>
  );
}

export type AccordionTriggerProps = JSX.ButtonHTMLAttributes<HTMLButtonElement>;

export function AccordionTrigger(props: AccordionTriggerProps): JSX.Element {
  const root = useContext(RootContext);
  const item = useItem();
  const [local, rest] = splitProps(props, ["class", "children", "onClick"]);
  const handleClick: JSX.EventHandler<HTMLButtonElement, MouseEvent> = (event) => {
    callHandler(local.onClick, event);
    if (!event.defaultPrevented && !item.disabled()) root?.toggle(item.value());
  };
  return (
    <h3 data-part="header">
      <button
        {...rest}
        {...domAttrs(accordionTriggerAttrs({ ids: item.ids, open: item.open(), disabled: item.disabled() }))}
        class={local.class}
        onClick={handleClick}
      >
        <span data-part="label">
          <span aria-hidden="true">{local.children}</span>
          <span>{local.children}</span>
        </span>
        <span data-part="chevron" aria-hidden="true">
          <Icon glyph={chevronRight} />
        </span>
      </button>
    </h3>
  );
}

export type AccordionContentProps = JSX.HTMLAttributes<HTMLDivElement>;

export function AccordionContent(props: AccordionContentProps): JSX.Element {
  const item = useItem();
  const [local, rest] = splitProps(props, ["class", "children", "ref"]);
  const behavior = createBehavior(accordionPanelBehavior, () => ({ open: item.open() }));
  return (
    <div {...rest} {...domAttrs(accordionPanelAttrs({ ids: item.ids }))} ref={mergeRefs(behavior.ref, local.ref)}>
      <div data-part="collapse-content">
        <div data-part="body" class={local.class}>
          {local.children}
        </div>
      </div>
    </div>
  );
}
