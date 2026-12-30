<script lang="ts">
  import { accordionPanelAttrs, accordionPanelBehavior } from "@zerx-ui/core/accordion";
  import type { AccordionContentProps } from "./accordion";
  import { behavior } from "./adapter.svelte";
  import { accordionItemContext } from "./context";

  let { class: className, children, ref = $bindable(), ...rest }: AccordionContentProps = $props();

  const item = accordionItemContext.require("AccordionContent");
  const panel = behavior(accordionPanelBehavior, () => ({ open: item.open }));
</script>

<div bind:this={ref} {...rest} {...accordionPanelAttrs({ ids: item.ids })} {@attach panel}>
  <div data-part="collapse-content">
    <div data-part="body" class={className}>
      {@render children?.()}
    </div>
  </div>
</div>
