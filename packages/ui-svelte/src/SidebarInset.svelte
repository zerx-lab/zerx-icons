<script lang="ts">
  import { sidebarPart } from "@zerx-ui/core/sidebar";
  import type { SidebarInsetProps } from "./sidebar";

  let { class: className, children, ref = $bindable(), ...rest }: SidebarInsetProps = $props();

  const attrs = sidebarPart("inset");
</script>

<main bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]}>
  {@render children?.()}
</main>
