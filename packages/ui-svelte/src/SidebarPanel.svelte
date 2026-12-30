<script lang="ts">
  import { sidebarPart, sidebarSurface } from "@zerx-ui/core/sidebar";
  import type { Snippet } from "svelte";
  import { surfaceContext } from "./context";

  /** 列与浮层里的面板;卡片外观时抬高表面级别。 */
  let { raised, children }: { raised: boolean; children: Snippet } = $props();

  const substrate = surfaceContext.get();
  const level = $derived(sidebarSurface(substrate?.()));
  surfaceContext.set(() => (raised ? level : (substrate?.() ?? 1)));
</script>

<div data-part="panel" data-sidebar="panel">
  <div {...sidebarPart("card")} data-surface={level}>
    {@render children()}
  </div>
</div>
