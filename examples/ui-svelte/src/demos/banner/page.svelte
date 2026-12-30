<!-- 模拟页面:页头、吸顶横幅、单独滚动的内容。`bars` 是代表页面内容的骨架条。 -->
<script module lang="ts">
  const hairline = "1px solid color-mix(in oklab, var(--zx-border) 60%, transparent)";

  export { bars };
</script>

<script lang="ts">
  import type { Snippet } from "svelte";

  let { height, action, banner }: { height: number; action: Snippet; banner: Snippet } = $props();
</script>

{#snippet bars(count: number)}
  <div style="display: flex; flex-direction: column; gap: 10px; width: 100%">
    {#each { length: count }, index}
      <div
        style="flex-shrink: 0; height: 12px; width: {[92, 76, 84, 60][index % 4]}%; border-radius: 4px; background: var(--zx-muted)"
      ></div>
    {/each}
  </div>
{/snippet}

<div
  style="display: flex; flex-direction: column; width: 100%; max-width: 560px; height: {height}px; overflow: hidden; border: {hairline}; border-radius: var(--zx-radius-container); background: var(--zx-background); color: var(--zx-foreground)"
>
  <div
    style="display: flex; flex-shrink: 0; align-items: center; justify-content: space-between; height: 44px; padding-inline: 16px; border-bottom: {hairline}; font-size: var(--zx-fs-subtitle)"
  >
    <span>Dashboard</span>
    {@render action?.()}
  </div>
  {@render banner?.()}
  <div style="flex: 1; min-height: 0; overflow: auto; padding: 16px">
    {@render bars(18)}
  </div>
</div>
