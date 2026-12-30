<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarGroupContentProps } from "./sidebar";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarGroupContentProps = $props();

  const attrs = sidebarPart("group-content");
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {@render children?.()}
</div>
