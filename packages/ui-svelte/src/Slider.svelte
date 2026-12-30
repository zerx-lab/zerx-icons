<script lang="ts">
  import {
    sliderAttrs,
    sliderBehavior,
    sliderBubbleAttrs,
    sliderDesign,
    sliderEditorAttrs,
    sliderScale,
    sliderThumbAttrs,
    sliderValueWidth,
    type SliderSize,
    type SliderValue,
  } from "@zerx-ui/core/slider";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/slider.css";
  import { untrack } from "svelte";
  import { behavior, controllable, mergeProps } from "./adapter.svelte";
  import type { SliderProps } from "./slider";

  let {
    value = $bindable(),
    defaultValue,
    onValueChange,
    min,
    max,
    step = 1,
    steps,
    size,
    variant = "pips",
    label,
    formatValue,
    disabled,
    showSteps,
    showValue,
    valuePosition,
    hideFill,
    trackBackground,
    fillBackground,
    thumbColor,
    thumbBorderColor,
    class: className,
    style,
    ref = $bindable(),
    ...rest
  }: SliderProps = $props();

  let outerSize = $state<SliderSize>("default");
  const design = $derived(
    sliderDesign(
      {
        value,
        defaultValue,
        size,
        steps,
        showSteps,
        showValue,
        valuePosition,
        trackBackground,
        fillBackground,
        hideFill,
        thumbColor,
        thumbBorderColor,
      },
      outerSize,
    ),
  );
  const scale = $derived(sliderScale({ min, max, step, steps }));
  // 非受控的初值只在挂载时取一次,之后改 `min` 不带着值走。
  const initial = untrack(() => defaultValue ?? scale.min);
  const selected = controllable<SliderValue>(
    () => value,
    (next) => {
      value = next;
    },
    () => initial,
    (next) => onValueChange?.(next),
  );
  const values = $derived(Array.isArray(selected.current) ? selected.current : [selected.current]);
  const range = $derived(Array.isArray(selected.current));
  const position = $derived(valuePosition ?? "left");
  const before = $derived(position === "left" || position === "top");
  const format = $derived(formatValue ?? String);
  // 行式版的数值文字与它的最小宽度。
  const text = $derived(format(values[0] ?? scale.min));
  const width = $derived(`${sliderValueWidth(scale, format)}ch`);

  const slider = behavior(sliderBehavior, () => ({
    design,
    // 展开:使用者原地改范围数组时行为也能收到。
    values: [...values],
    onValueChange: (next: number[]) => {
      selected.current = range ? [next[0] as number, next[1] as number] : (next[0] as number);
    },
    min,
    max,
    step,
    steps,
    disabled,
    variant,
    showValue,
    valuePosition,
    formatValue,
    onSizeChange: (next: SliderSize) => {
      outerSize = next;
    },
  }));
  const attrs = $derived(
    sliderAttrs({
      design,
      variant,
      values,
      valuePosition,
      disabled,
      size,
      thumbBorder: thumbBorderColor !== undefined,
    }),
  );
  const thumbs = $derived(
    values.map((_, index) => sliderThumbAttrs({ index, values, scale, label, disabled, formatValue })),
  );
</script>

{#snippet bubble()}
  <div {...sliderBubbleAttrs()}>
    <span data-part="bubble-text"></span>
    <span data-part="bubble-previous"></span>
  </div>
{/snippet}

{#snippet dots(current?: number)}
  <span data-part="dots">
    {#each scale.stops() as stop (stop)}
      <span data-part="dot" data-current={stop === current ? "" : undefined} style:--zx-slider-p={scale.percent(stop)}></span>
    {/each}
  </span>
{/snippet}

{#snippet sizer(end: number)}
  <span data-part="sizer" aria-hidden="true">{label ? `${label}: ` : ""}{format(end)}{#if range}<span data-part="separator">–</span>{format(end)}{/if}</span>
{/snippet}

{#snippet number()}
  {#if (showValue ?? true) && position !== "tooltip"}
    <div data-part="value" data-zx-size="default">
      {@render sizer(scale.min)}
      {@render sizer(scale.max)}
      <span data-part="text">{#if label}<span data-part="prefix">{`${label}: `}</span>{/if}{#each values as item, index (index)}{#if index > 0}<span data-part="separator">–</span>{/if}<span data-part="number" data-index={index}>{format(item)}</span><input type="text" {...sliderEditorAttrs(index, range)} />{/each}</span>
    </div>
  {/if}
{/snippet}

<!-- 两套设计分在两个分支里:换设计即换一套节点,行为随之重建。 -->
{#if design === "row"}
  <div
    bind:this={ref}
    {...mergeProps(rest, { ...attrs })}
    class={[attrs.class, className]}
    {style}
    style:--zx-slider-track={trackBackground}
    style:--zx-slider-fill={fillBackground}
    style:--zx-slider-thumb={thumbColor}
    style:--zx-slider-thumb-border={thumbBorderColor}
    {@attach slider}
  >
    <div data-part="hit">
      <div data-part="row">
        {#if variant === "pips"}
          {@render dots(values[0])}
          <span data-part="mask" aria-hidden="true">
            <span data-part="mask-label">{label}</span>
            <span data-part="mask-value" style:min-inline-size={width}>{text}</span>
          </span>
        {/if}
        <span data-part="fill"></span>
        <span data-part="preview"></span>
        <span data-part="line"></span>
        <span data-part="label">{label}</span>
        <span data-part="number" style:min-inline-size={width}>{text}</span>
        {#if variant === "scrubber"}
          <span data-part="grip"></span>
        {/if}
      </div>
    </div>
    {@render bubble()}
    <span {...thumbs[0]}></span>
  </div>
{:else}
  <div
    bind:this={ref}
    {...mergeProps(rest, { ...attrs })}
    class={[attrs.class, className]}
    {style}
    style:--zx-slider-track={trackBackground}
    style:--zx-slider-fill={fillBackground}
    style:--zx-slider-thumb={thumbColor}
    style:--zx-slider-thumb-border={thumbBorderColor}
    {@attach slider}
  >
    {#if before}{@render number()}{/if}
    <div data-part="area">
      <div data-part="hit">
        <span data-part="track">
          {#if !hideFill}
            <span data-part="fill"></span>
          {/if}
          <span data-part="preview"></span>
        </span>
        {#if showSteps}{@render dots()}{/if}
        {#each thumbs as thumb, index (index)}
          <span {...thumb}><span data-part="knob"></span></span>
        {/each}
      </div>
      {#if showValue ?? true}
        {#if position === "tooltip"}
          {#each values as _, index (index)}
            {@render bubble()}
          {/each}
        {:else}
          {@render bubble()}
        {/if}
      {/if}
    </div>
    {#if !before}{@render number()}{/if}
  </div>
{/if}
