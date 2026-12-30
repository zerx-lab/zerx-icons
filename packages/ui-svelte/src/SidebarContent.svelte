<script lang="ts">
  import { sidebarContentBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
  import { behavior } from "./adapter.svelte";
  import type { SidebarContentProps } from "./sidebar";

  let { viewportClassName, class: className, children, ref = $bindable(), ...rest }: SidebarContentProps = $props();

  const content = behavior(sidebarContentBehavior, () => undefined);
  const attrs = sidebarPart("content");
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach content}>
  <div data-part="viewport" data-zx-scroll-fade="y" class={viewportClassName}>
    <div data-part="viewport-content">
      {@render children?.()}
    </div>
  </div>
  <div data-part="scrollbar" aria-hidden="true">
    <div data-part="thumb"></div>
  </div>
</div>
