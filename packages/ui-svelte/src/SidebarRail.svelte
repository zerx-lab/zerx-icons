<script lang="ts">
  import { sidebarRailAttrs } from "@zerx-ui/core/sidebar";
  import { mergeProps } from "./adapter.svelte";
  import { sidebarContext } from "./context";
  import KbdGroup from "./KbdGroup.svelte";
  import type { SidebarRailProps } from "./sidebar";
  import Tooltip from "./Tooltip.svelte";

  let { tooltipOpen, class: className, ref = $bindable(), ...rest }: SidebarRailProps = $props();

  const sidebar = sidebarContext.require("SidebarRail");
  const attrs = $derived(sidebarRailAttrs({ lit: tooltipOpen === true }));
</script>

{#snippet tip()}
  <span class="zx-sidebar-rail-tip">
    <span><b>Drag</b> to resize</span>
    <span><b>Click</b> to collapse{#if sidebar.shortcut !== null}<KbdGroup keys={[sidebar.shortcut]} tone="inverted" />{/if}</span>
  </span>
{/snippet}

<Tooltip
  content={tip}
  side={sidebar.side === "left" ? "right" : "left"}
  sideOffset={8}
  followCursor="y"
  open={sidebar.dragging ? false : tooltipOpen}
>
  {#snippet child(props)}
    <button bind:this={ref} {...mergeProps(props, rest, { ...attrs }, { class: className })}></button>
  {/snippet}
</Tooltip>
