<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarFooterProps } from "./sidebar";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarFooterProps = $props();

  const attrs = sidebarPart("footer");
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {@render children?.()}
</div>
