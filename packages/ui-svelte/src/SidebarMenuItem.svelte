<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import { sidebarMenuContext } from "./context";
  import type { SidebarMenuItemProps } from "./sidebar";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarMenuItemProps = $props();

  sidebarMenuContext.get()?.track();
  const attrs = sidebarPart("menu-item");
</script>

<li bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {@render children?.()}
</li>
