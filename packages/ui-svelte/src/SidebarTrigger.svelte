<script lang="ts">
  import { sidebar as panelIcon } from "@zerx-ui/core/glyphs";
  import { sidebarShortcut, sidebarTriggerAttrs, sidebarTriggerLabel } from "@zerx-ui/core/sidebar";
  import "@zerx-ui/core/styles/sidebar.css";
  import { mergeProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import { sidebarContext } from "./context";
  import Icon from "./Icon.svelte";
  import type { SidebarTriggerProps } from "./sidebar";
  import Tooltip from "./Tooltip.svelte";

  let {
    size = "icon",
    onclick,
    onClick,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarTriggerProps = $props();

  const sidebar = sidebarContext.require("SidebarTrigger");

  function click(event: Parameters<NonNullable<SidebarTriggerProps["onclick"]>>[0]): void {
    onclick?.(event);
    onClick?.();
    if (!event.defaultPrevented) sidebar.toggleSidebar();
  }
</script>

<!-- 快捷键关闭时仍显示这一侧的默认键。 -->
<Tooltip
  content={sidebarTriggerLabel(sidebar.isMobile ? sidebar.openMobile : sidebar.open)}
  shortcut={sidebar.shortcut ?? sidebarShortcut(sidebar.side, undefined) ?? undefined}
  side="bottom"
>
  {#snippet child(tip)}
    <Button
      bind:ref
      {...mergeProps(tip, rest, { ...sidebarTriggerAttrs({ side: sidebar.side }) })}
      variant="ghost"
      {size}
      label="Toggle Sidebar"
      class={["zx-sidebar-trigger", className]}
      onclick={click}
    >
      {#if children}{@render children()}{:else}<Icon glyph={panelIcon} />{/if}
    </Button>
  {/snippet}
</Tooltip>
