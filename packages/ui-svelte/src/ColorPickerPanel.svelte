<!-- 面板本体:嵌在页面里与放进弹层共用。 -->
<script lang="ts">
  import {
    channelValue,
    colorChannels,
    colorEyedropperAttrs,
    colorFormatAttrs,
    colorHexBehavior,
    colorInputAttrs,
    colorPanelAttrs,
    colorPanelStyle,
    colorSquareAttrs,
    colorSquareBehavior,
    colorSwatchCellAttrs,
    colorSwatchesBehavior,
    eyedropperSupported,
    hexText,
    normalizeColor,
    pickColor,
    pickScreenColor,
    setChannel,
    swatchOf,
    swatchSelected,
  } from "@zerx-ui/core/color-picker";
  import { chevronDown, eyedropper } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/color-picker.css";
  import { untrack } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { behavior, mergeProps, type ChildProps } from "./adapter.svelte";
  import type { ColorController } from "./color-picker.svelte";
  import type { ColorPickerProps } from "./color-picker";
  import ColorPickerChannel from "./ColorPickerChannel.svelte";
  import ColorPickerFormatList from "./ColorPickerFormatList.svelte";
  import { surfaceContext } from "./context";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import Icon from "./Icon.svelte";
  import Slider from "./Slider.svelte";
  import Tooltip from "./Tooltip.svelte";
  import TooltipGroup from "./TooltipGroup.svelte";

  let {
    state: controller,
    inPopover = false,
    swatches,
    hideEyedropper,
    formatOpen,
    defaultFormatOpen = false,
    size,
    class: className,
    style,
    ref = $bindable(),
    ...rest
  }: Omit<HTMLAttributes<HTMLDivElement>, "children"> &
    Pick<ColorPickerProps, "swatches" | "hideEyedropper" | "formatOpen" | "defaultFormatOpen" | "size" | "ref"> & {
      state: ColorController;
      inPopover?: boolean;
    } = $props();

  const substrate = surfaceContext.get();
  // 嵌在页面里时面板自己抬了一层,里面的弹层要在它之上;弹层里已经由 Popover 抬过。
  if (!untrack(() => inPopover)) surfaceContext.set(() => Math.max(substrate?.() ?? 1, 3));

  const color = $derived(controller.model.color);
  const vars = $derived(colorPanelStyle(color));
  const attrs = $derived(colorPanelAttrs({ size, substrate: substrate?.(), popover: inPopover }));

  let canPick = $state(false);
  $effect(() => {
    canPick = eyedropperSupported();
  });

  const square = behavior(colorSquareBehavior, () => ({
    s: color.s,
    v: color.v,
    onChange: (next) =>
      controller.change({ color: { ...controller.model.color, ...next }, okHue: controller.model.okHue }),
  }));
  const hex = behavior(colorHexBehavior, () => ({ text: hexText(color), onCommit: pick }));
  const swatchRow = behavior(colorSwatchesBehavior, () => ({ onPick: pick }));

  function pick(input: string): void {
    const next = pickColor(controller.model, input);
    if (next) controller.change(next);
  }

  const chips = $derived(swatches?.map(swatchOf) ?? []);

  // `formatOpen` 没有回调,受控时开合完全由它决定,不能写回 prop。
  const initialFormatOpen = untrack(() => defaultFormatOpen);
  let innerFormatOpen = $state(initialFormatOpen);
  const menuOpen = $derived(formatOpen ?? innerFormatOpen);
</script>

{#snippet cell(swatch: ReturnType<typeof swatchOf>, props?: ChildProps)}
  <button
    type="button"
    {...mergeProps(props, { ...colorSwatchCellAttrs(swatch.color, swatch.label, swatchSelected(color, swatch.color)) })}
  >
    <!-- 省略 `#` 的 hex 不是合法 CSS,归一后再画;命名色原样。 -->
    <span data-part="chip" style:--zx-swatch={normalizeColor(swatch.color) ?? swatch.color}></span>
  </button>
{/snippet}

<div
  bind:this={ref}
  {...rest}
  {...attrs}
  class={[attrs.class, className]}
  {style}
  style:--zx-color-hue={vars["--zx-color-hue"]}
  style:--zx-color-s={vars["--zx-color-s"]}
  style:--zx-color-v={vars["--zx-color-v"]}
  style:--zx-color-rgb={vars["--zx-color-rgb"]}
>
  <div {...colorSquareAttrs()} {@attach square}>
    <span data-part="thumb" aria-hidden="true"></span>
    <span data-part="ghost" aria-hidden="true"></span>
  </div>
  <Slider
    data-part="hue"
    label="Hue"
    size="compact"
    min={0}
    max={360}
    step={1}
    hideFill
    bind:value={() => Math.round(color.h),
    (next) => controller.change({ color: { ...controller.model.color, h: Number(next) }, okHue: undefined })}
    trackBackground="var(--zx-color-hue-track)"
    thumbColor="hsl(var(--zx-color-hue) 100% 50%)"
    thumbBorderColor="rgb(255 255 255 / 0.9)"
  />
  <Slider
    data-part="alpha"
    label="Alpha"
    size="compact"
    min={0}
    max={100}
    step={1}
    hideFill
    bind:value={() => Math.round(color.a * 100),
    (next) =>
      controller.change({
        color: { ...controller.model.color, a: Number(next) / 100 },
        okHue: controller.model.okHue,
      })}
    trackBackground="var(--zx-color-alpha-track)"
    thumbColor="rgb(var(--zx-color-rgb))"
    thumbBorderColor="rgb(255 255 255 / 0.9)"
  />
  <div data-part="row">
    <DropdownMenu bind:open={() => menuOpen, (next) => (innerFormatOpen = !!next)} {size}>
      <DropdownTrigger>
        {#snippet child(props)}
          <button type="button" {...mergeProps(props, { ...colorFormatAttrs() })}>
            <span>{controller.format.toUpperCase()}</span>
            <Icon glyph={chevronDown} />
          </button>
        {/snippet}
      </DropdownTrigger>
      <ColorPickerFormatList format={controller.format} onSelect={controller.selectFormat} stealth={initialFormatOpen} />
    </DropdownMenu>
    {#if canPick && !hideEyedropper}
      <button
        type="button"
        {...colorEyedropperAttrs()}
        onclick={() => void pickScreenColor().then((picked) => picked && pick(picked))}
      >
        <Icon glyph={eyedropper} />
      </button>
    {/if}
  </div>
  <div data-part="fields" data-format={controller.format}>
    <TooltipGroup delayDuration={300}>
      {#if controller.format === "hex"}
        <Tooltip content="Hex" sideOffset={8}>
          {#snippet child(props)}
            <label data-part="hex" {...props}>
              <span aria-hidden="true">#</span>
              <input type="text" autocomplete="off" spellcheck="false" {...colorInputAttrs("Hex")} {@attach hex} />
            </label>
          {/snippet}
        </Tooltip>
      {/if}
      {#each colorChannels[controller.format] as spec (`${controller.format}-${spec.channel}`)}
        <Tooltip content={spec.label} sideOffset={8}>
          {#snippet child(props)}
            <label data-part="channel" {...props}>
              <ColorPickerChannel
                {spec}
                value={channelValue(color, spec.channel, controller.model.okHue)}
                onCommit={(next) => controller.change(setChannel(controller.model, spec, next))}
              />
            </label>
          {/snippet}
        </Tooltip>
      {/each}
    </TooltipGroup>
  </div>
  {#if chips.length > 0}
    <div data-part="swatches" {@attach swatchRow}>
      <div data-part="highlight" aria-hidden="true"></div>
      <TooltipGroup delayDuration={300}>
        {#each chips as swatch, index (index)}
          {#if swatch.label}
            <Tooltip content={swatch.label} sideOffset={2}>
              {#snippet child(props)}
                {@render cell(swatch, props)}
              {/snippet}
            </Tooltip>
          {:else}
            {@render cell(swatch)}
          {/if}
        {/each}
      </TooltipGroup>
    </div>
  {/if}
</div>
