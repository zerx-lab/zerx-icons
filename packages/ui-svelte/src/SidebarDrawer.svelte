<script lang="ts">
  import {
    sidebarDrawerAttrs,
    sidebarDrawerBehavior,
    sidebarPart,
    sidebarSurface,
    type SidebarSide,
  } from "@zerx-ui/core/sidebar";
  import { behavior } from "./adapter.svelte";
  import { sidebarContext, surfaceContext } from "./context";
  import type { SidebarProps } from "./sidebar";

  /** 窄屏抽屉,挂在 portal 里。 */
  let {
    side,
    onExitComplete,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarProps & { side: SidebarSide; onExitComplete: () => void } = $props();

  const sidebar = sidebarContext.require("Sidebar");
  const substrate = surfaceContext.get();
  surfaceContext.set(() => sidebarSurface(substrate?.(), true));

  const drawer = behavior(sidebarDrawerBehavior, () => ({
    open: sidebar.openMobile,
    side,
    source: () => sidebar.root,
    onOpenChange: sidebar.setOpenMobile,
    onExitComplete,
  }));
  const attrs = $derived(sidebarDrawerAttrs({ side, substrate: substrate?.() }));
</script>

<div {...sidebarPart("scrim")} aria-hidden="true"></div>
<div
  bind:this={ref}
  {...rest}
  {...attrs}
  class={[attrs.class, className]}
  style:--sidebar-width={sidebar.width}
  style:--sidebar-width-mobile={sidebar.widthMobile}
  {@attach drawer}
>
  {@render children?.()}
</div>
