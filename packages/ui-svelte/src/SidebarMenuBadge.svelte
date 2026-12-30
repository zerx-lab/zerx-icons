<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarMenuBadgeProps } from "./sidebar";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarMenuBadgeProps = $props();

  const attrs = sidebarPart("menu-badge");
</script>

<span bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {@render children?.()}
</span>
