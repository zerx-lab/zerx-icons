<!-- 160×160 的幻灯片框。换页时新旧页名同时过渡;减少动态效果时只淡入淡出。 -->
<script module lang="ts">
  export const pages = ["Home", "Search", "Library", "Settings"];

  /** 换页时页名的水平位移。 */
  const SHIFT = 24;
</script>

<script lang="ts">
  import { animate, reducedMotion } from "@zerx-ui/core/motion";
  import { untrack } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";

  let {
    names,
    index,
    direction,
    style,
    ...rest
  }: HTMLAttributes<HTMLDivElement> & {
    names: readonly string[];
    index: number;
    /** 1:前进,新页名从前进方向一侧进来;-1:后退。 */
    direction: 1 | -1;
  } = $props();

  let root: HTMLDivElement;
  const initial = untrack(() => index);
  let previous = initial;

  $effect(() => {
    const next = index;
    untrack(() => {
      const before = previous;
      if (before === next) return;
      previous = next;
      const labels = root.querySelectorAll<HTMLElement>("[data-slide]");
      const entering = labels[next];
      const leaving = labels[before];
      const shift = reducedMotion() ? 0 : SHIFT * direction;
      if (entering) animate(entering, { x: 0, opacity: 1 }, "moderate", { from: { x: shift, opacity: 0 } });
      if (leaving) animate(leaving, { x: -shift, opacity: 0 }, { exit: "moderate" });
    });
  });
</script>

<div
  bind:this={root}
  {...rest}
  aria-live="polite"
  style="display: grid; place-items: center; width: 160px; height: 160px; overflow: hidden; border: 1px solid color-mix(in oklab, var(--zx-border) 60%, transparent); border-radius: var(--zx-radius-container); background: var(--zx-background); color: var(--zx-foreground); font-size: var(--zx-fs-title); line-height: var(--zx-lh-title); {style ??
    ''}"
>
  {#each names as name, at (name)}
    <span data-slide="" aria-hidden={at !== index} style="grid-area: 1 / 1; opacity: {at === initial ? 1 : 0}">{name}</span>
  {/each}
</div>
