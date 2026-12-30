<script lang="ts">
  import { accordionIds, accordionItemAttrs } from "@zerx-ui/core/accordion";
  import type { AccordionItemProps } from "./accordion";
  import { accordionContext, accordionItemContext } from "./context";

  let {
    value,
    disabled = false,
    highlight,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: AccordionItemProps = $props();

  const root = accordionContext.require("AccordionItem");
  const uid = $props.id();
  const ids = accordionIds(`zx-${uid}`);
  const open = $derived(root.open.includes(value));

  accordionItemContext.set({
    ids,
    get value() {
      return value;
    },
    get open() {
      return open;
    },
    get disabled() {
      return disabled;
    },
  });

  const attrs = $derived(accordionItemAttrs({ value, open, disabled, highlight: root.highlight ?? highlight }));
</script>

<div bind:this={ref} {...rest} {...attrs} class={className}>
  <div data-part="tint" aria-hidden="true"></div>
  {@render children?.()}
</div>
