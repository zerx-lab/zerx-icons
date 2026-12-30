<script lang="ts">
  import {
    colorFieldAttrs,
    colorFieldBehavior,
    colorRemoveAttrs,
    colorTriggerAttrs,
    defaultColor,
    hexText,
    triggerText,
    type ColorFormat,
  } from "@zerx-ui/core/color-picker";
  import { close } from "@zerx-ui/core/glyphs";
  import "@zerx-ui/core/styles/base.css";
  import "@zerx-ui/core/styles/color-picker.css";
  import { untrack } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import { behavior, controllable, mergeProps } from "./adapter.svelte";
  import { createColor } from "./color-picker.svelte";
  import type { ColorPickerPopoverProps } from "./color-picker";
  import ColorPickerPanel from "./ColorPickerPanel.svelte";
  import ColorTile from "./ColorTile.svelte";
  import Icon from "./Icon.svelte";
  import Popover from "./Popover.svelte";

  let {
    value = $bindable(),
    defaultValue = defaultColor,
    onValueChange,
    format = $bindable(),
    defaultFormat = "hex",
    onFormatChange,
    swatches,
    hideEyedropper,
    formatOpen,
    defaultFormatOpen,
    size,
    triggerLabel,
    triggerLabelPosition = "left",
    triggerShowValue = true,
    triggerShowRemove = false,
    onTriggerRemove,
    open = $bindable(),
    defaultOpen = false,
    onOpenChange,
    class: className,
    onclick,
    ref = $bindable(),
    ...rest
  }: ColorPickerPopoverProps = $props();

  const initial = untrack(() => ({ format: defaultFormat, open: defaultOpen }));
  const shownFormat = controllable<ColorFormat>(
    () => format,
    (next) => {
      format = next;
    },
    () => initial.format,
    (next) => onFormatChange?.(next),
  );
  const color = createColor({
    value: () => value,
    setValue: (next) => {
      value = next;
    },
    initialValue: untrack(() => defaultValue),
    onValueChange: (next, parsed) => onValueChange?.(next, parsed),
    format: shownFormat,
  });
  const opened = controllable(
    () => open,
    (next) => {
      open = next;
    },
    () => initial.open,
    (next) => onOpenChange?.(next),
  );
  const setOpen = (next: boolean) => {
    opened.current = next;
  };

  let trigger: HTMLButtonElement | null = null;
  let field: HTMLDivElement | null = null;
  let panel: HTMLDivElement | null = null;
  const captureTrigger: Attachment<HTMLButtonElement> = (node) => {
    trigger = node;
  };
  const fieldBehavior = behavior(colorFieldBehavior, () => ({}));
  const captureField: Attachment<HTMLDivElement> = (node) => {
    field = node;
    return fieldBehavior(node);
  };

  const attrs = $derived(colorTriggerAttrs({ open: opened.current, size }));

  function toggle(event: Parameters<NonNullable<ColorPickerPopoverProps["onclick"]>>[0]): void {
    onclick?.(event);
    if (!event.defaultPrevented) setOpen(!opened.current);
  }
</script>

{#snippet label()}
  {#if triggerLabel}<span data-part="label">{triggerLabel}</span>{/if}
{/snippet}

{#snippet button()}
  <button
    bind:this={ref}
    type="button"
    {...mergeProps(rest, { ...attrs })}
    class={[attrs.class, className]}
    onclick={toggle}
    {@attach captureTrigger}
  >
    {#if triggerLabelPosition === "left"}{@render label()}{/if}
    <ColorTile color={`#${hexText(color.model.color)}`} />
    {#if triggerShowValue}<span data-part="hex">{triggerText(value, color.model.color)}</span>{/if}
    {#if triggerLabelPosition === "right"}{@render label()}{/if}
  </button>
{/snippet}

{#if triggerShowRemove}
  <div {...colorFieldAttrs({ size })} {@attach captureField}>
    <div data-part="highlight" aria-hidden="true"></div>
    {@render button()}
    <button type="button" {...colorRemoveAttrs()} onclick={() => onTriggerRemove?.()}>
      <Icon glyph={close} />
    </button>
  </div>
{:else}
  {@render button()}
{/if}
<Popover
  shield
  open={opened.current}
  onOpenChange={setOpen}
  anchor={() => (triggerShowRemove ? field : trigger)}
  initialFocus={() => panel?.querySelector<HTMLElement>("[data-part='square']")}
  returnFocus={() => trigger}
  panel={{ class: "zx-color-popover", size }}
  bind:panelRef={() => panel, (node) => (panel = node ?? null)}
>
  <ColorPickerPanel
    state={color}
    inPopover
    {swatches}
    {hideEyedropper}
    {formatOpen}
    {defaultFormatOpen}
    {size}
  />
</Popover>
