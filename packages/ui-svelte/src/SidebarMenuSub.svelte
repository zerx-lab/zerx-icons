<script lang="ts">
  import { sidebarPart, sidebarSubBehavior } from "@zerx-ui/core/sidebar";
  import { behavior } from "./adapter.svelte";
  import type { SidebarMenuSubProps } from "./sidebar";

  let { open = true, class: className, children, ref = $bindable(), ...rest }: SidebarMenuSubProps = $props();

  const sub = behavior(sidebarSubBehavior, () => ({ open }));
  const attrs = sidebarPart("sub");
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} data-open={String(open)} {@attach sub}>
  <div data-part="collapse-content">
    <div data-part="sub-list">
      <div data-part="indicator" aria-hidden="true"></div>
      <ul>
        {@render children?.()}
      </ul>
    </div>
  </div>
</div>
