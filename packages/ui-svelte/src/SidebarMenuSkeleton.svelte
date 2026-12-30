<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarMenuSkeletonProps } from "./sidebar";

  let { showIcon = false, class: className, ref = $bindable(), ...rest }: SidebarMenuSkeletonProps = $props();

  const attrs = sidebarPart("skeleton");
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} aria-hidden="true">
  {#if showIcon}<span data-part="skeleton-icon"></span>{/if}
  <span data-part="skeleton-text"></span>
</div>
