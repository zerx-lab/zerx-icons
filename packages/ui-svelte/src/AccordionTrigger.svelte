<script lang="ts">
  import { accordionTriggerAttrs } from "@zerx-ui/core/accordion";
  import { chevronRight } from "@zerx-ui/core/glyphs";
  import type { AccordionTriggerProps } from "./accordion";
  import { mergeProps } from "./adapter.svelte";
  import { accordionContext, accordionItemContext } from "./context";
  import Icon from "./Icon.svelte";

  let { class: className, children, onclick, ref = $bindable(), ...rest }: AccordionTriggerProps = $props();

  const root = accordionContext.require("AccordionTrigger");
  const item = accordionItemContext.require("AccordionTrigger");
  const attrs = $derived(accordionTriggerAttrs({ ids: item.ids, open: item.open, disabled: item.disabled }));

  function click(event: MouseEvent & { currentTarget: EventTarget & HTMLButtonElement }): void {
    onclick?.(event);
    if (!event.defaultPrevented && !item.disabled) root.toggle(item.value);
  }
</script>

<h3 data-part="header">
  <button bind:this={ref} {...mergeProps(rest, { ...attrs })} class={className} onclick={click}>
    <span data-part="label">
      <span aria-hidden="true">{@render children?.()}</span>
      <span>{@render children?.()}</span>
    </span>
    <span data-part="chevron" aria-hidden="true"><Icon glyph={chevronRight} /></span>
  </button>
</h3>
