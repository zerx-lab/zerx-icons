<script lang="ts">
  import { carouselDotAttrs, carouselDotLabel, carouselDotsAttrs, carouselDotsBehavior } from "@zerx-ui/core/carousel-dots";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/carousel-dots.css";
  import { behavior, controllable } from "./adapter.svelte";
  import type { CarouselDotsProps } from "./carousel-dots";

  let {
    count,
    value = $bindable(),
    defaultValue = 0,
    onValueChange,
    autoplay,
    progress,
    getLabel = carouselDotLabel,
    class: className,
    ref = $bindable(),
    ...rest
  }: CarouselDotsProps = $props();

  const index = controllable(
    () => value,
    (next) => {
      value = next;
    },
    () => defaultValue,
  );
  // 点当前点也要回调,所以回调不交给 `controllable`(它只在值变化时调)。
  function select(next: number): void {
    index.current = next;
    onValueChange?.(next);
  }
  const dots = behavior(carouselDotsBehavior, () => ({
    count,
    value: index.current,
    autoplay,
    progress,
    onAdvance: select,
  }));
  const attrs = carouselDotsAttrs();
</script>

<div bind:this={ref} {...rest} {...attrs} class={[attrs.class, className]} {@attach dots}>
  <div data-part="highlight" aria-hidden="true"></div>
  {#each { length: count }, at}
    <button {...carouselDotAttrs({ label: getLabel(at), current: at === index.current })} onclick={() => select(at)}>
      <span data-part="track">
        {#if at === index.current}<span data-part="fill" aria-hidden="true"></span>{/if}
      </span>
    </button>
  {/each}
</div>
