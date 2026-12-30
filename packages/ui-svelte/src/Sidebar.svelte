<script lang="ts">
  import { sidebarAttrs, sidebarBehavior, sidebarPeekEdgeAttrs } from "@zerx-ui/core/sidebar";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/sidebar.css";
  import { behavior, createHeld } from "./adapter.svelte";
  import { sidebarContext } from "./context";
  import Portal from "./Portal.svelte";
  import type { SidebarProps } from "./sidebar";
  import SidebarDrawer from "./SidebarDrawer.svelte";
  import SidebarPanel from "./SidebarPanel.svelte";
  import SidebarRail from "./SidebarRail.svelte";

  let {
    side = "left",
    variant,
    collapsible = "offcanvas",
    rail = true,
    railTooltipOpen,
    bordered,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarProps = $props();

  const sidebar = sidebarContext.require("Sidebar");
  $effect.pre(() => sidebar.setSide(side));

  // 跨过断点时先让桌面列淡出,再换成抽屉。
  let gone = $state(false);
  let returned = $state(false);
  $effect.pre(() => {
    if (!sidebar.isMobile && gone) {
      gone = false;
      returned = true;
    }
  });
  const drawer = $derived(sidebar.isMobile && gone);
  const held = createHeld(() => drawer && sidebar.openMobile);

  const column = behavior(sidebarBehavior, () => ({
    open: sidebar.open,
    side,
    peeking: sidebar.isPeeking,
    mobile: sidebar.isMobile,
    appear: returned,
    width: sidebar.width,
    onOpenChange: sidebar.setOpen,
    onResize: sidebar.resize,
    onDraggingChange: sidebar.setDragging,
    onDissolved: () => {
      gone = true;
    },
  }));
  const attrs = $derived(sidebarAttrs({ side, variant, collapsible, bordered, open: sidebar.open }));
</script>

{#if collapsible === "none"}
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
    <div data-part="clip">
      <SidebarPanel raised={variant === "floating"}>{@render children?.()}</SidebarPanel>
    </div>
  </div>
{:else if drawer}
  {#if held.mounted}
    <Portal>
      <SidebarDrawer bind:ref {...rest} {side} class={className} onExitComplete={held.release}>
        {@render children?.()}
      </SidebarDrawer>
    </Portal>
  {/if}
{:else}
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach column}>
    <div data-part="clip">
      <SidebarPanel raised={variant === "floating" || sidebar.isPeeking}>{@render children?.()}</SidebarPanel>
      {#if rail}<SidebarRail tooltipOpen={railTooltipOpen} />{/if}
    </div>
    {#if sidebar.peek !== "none"}
      <button {...sidebarPeekEdgeAttrs({ peeking: sidebar.isPeeking })}></button>
    {/if}
  </div>
{/if}
