<!-- Banner 与 Confirmation 共用的外层:占位行、动画层、图标。 -->
<script lang="ts">
  import { bannerAttrs, bannerBehavior, bannerGlyphs, type BannerMotion, type BannerOptions } from "@zerx-ui/core/banner";
  import { info } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/banner.css";
  import { untrack, type Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { behavior, createHeld } from "./adapter.svelte";
  import Icon from "./Icon.svelte";

  let {
    open,
    status = "default",
    contrast,
    variant,
    size,
    motion,
    surface,
    icon,
    children,
    class: className,
    ref = $bindable(),
    ...rest
  }: Omit<HTMLAttributes<HTMLDivElement>, "role" | "title"> &
    BannerOptions & {
      open: boolean;
      motion?: BannerMotion;
      surface: HTMLAttributes<HTMLDivElement>;
      icon?: Snippet;
      ref?: HTMLDivElement | null;
    } = $props();

  const held = createHeld(() => open);
  // 关着过一次之后挂上的节点播进场。
  let appear = $state(untrack(() => !open));
  $effect.pre(() => {
    if (!open) appear = true;
  });
  const banner = behavior(bannerBehavior, () => ({
    open,
    variant,
    appear,
    motion,
    onExitComplete: held.release,
  }));
  const attrs = $derived(bannerAttrs({ status, contrast, variant, size }));
  /** `default` 画 info 图标,没有自带图形。 */
  const glyph = $derived(status === "default" ? undefined : bannerGlyphs[status]);
</script>

{#if held.mounted}
  <div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach banner}>
    <div data-part="track">
      <div data-part="motion">
        <div {...surface}>
          <span data-part="icon" aria-hidden="true">
            {#if icon}
              {@render icon()}
            {:else if !glyph}
              <Icon glyph={info} />
            {:else}
              <svg viewBox="0 0 24 24" aria-hidden="true">
                <path data-part="shape" data-stroked={glyph.stroked ? "" : undefined} d={glyph.shape} />
                {#each glyph.marks as d (d)}<path data-part="mark" {d} />{/each}
              </svg>
            {/if}
          </span>
          {@render children?.()}
        </div>
      </div>
    </div>
  </div>
{/if}
