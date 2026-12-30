<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarGroupActionsProps } from "./sidebar";
  import TooltipGroup from "./TooltipGroup.svelte";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarGroupActionsProps = $props();

  const attrs = sidebarPart("group-actions");
</script>

<TooltipGroup>
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
    {@render children?.()}
  </div>
</TooltipGroup>
