<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarSeparatorProps } from "./sidebar";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarSeparatorProps = $props();

  const attrs = sidebarPart("separator");
</script>

<div bind:this={ref} {...rest} {...attrs} role="separator" class={[attrs.class, className]}>
  {@render children?.()}
</div>
