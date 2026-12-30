<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarHeaderProps } from "./sidebar";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarHeaderProps = $props();

  const attrs = sidebarPart("header");
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {@render children?.()}
</div>
