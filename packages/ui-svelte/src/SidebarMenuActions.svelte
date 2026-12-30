<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarMenuActionsProps } from "./sidebar";
  import TooltipGroup from "./TooltipGroup.svelte";

  let {
    showOnHover = false,
    class: className,
    children,
    ref = $bindable(),
    ...rest
  }: SidebarMenuActionsProps = $props();

  const attrs = sidebarPart("menu-actions");
</script>

<TooltipGroup>
  <div
    bind:this={ref}
    {...rest}
    {...attrs}
    class={[attrs.class, className]}
    data-show-on-hover={showOnHover ? "" : undefined}
  >
    {@render children?.()}
  </div>
</TooltipGroup>
