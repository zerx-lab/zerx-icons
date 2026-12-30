<script lang="ts">
  import { sidebarMenuBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
  import { behavior } from "./adapter.svelte";
  import { sidebarMenuContext } from "./context";
  import { createRevision } from "./revision.svelte";
  import type { SidebarMenuProps } from "./sidebar";

  let { size, focusRing = true, class: className, children, ref = $bindable(), ...rest }: SidebarMenuProps = $props();

  const rows = createRevision();
  sidebarMenuContext.set(rows);

  const menu = behavior(sidebarMenuBehavior, () => {
    // 行增删后要重新量高亮与选中底。
    void rows.current;
    return { focusRing };
  });
  const attrs = sidebarPart("menu");
</script>

<div bind:this={ref} {...rest} {...attrs} data-zx-size={size} class={[attrs.class, className]} {@attach menu}>
  <div data-part="highlight" aria-hidden="true"></div>
  <div data-part="indicator" aria-hidden="true"></div>
  <div data-part="focus-ring" aria-hidden="true"></div>
  <ul data-part="menu-list">
    {@render children?.()}
  </ul>
</div>
