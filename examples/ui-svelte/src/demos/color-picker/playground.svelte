<script lang="ts">
  import { ColorPicker, ColorPickerPopover, type ColorFormat } from "@zerx-ui/svelte";

  let {
    popover = false,
    format = "hex",
    swatches = false,
    hideEyedropper = false,
    size = "auto",
    triggerLabel = "Fill",
    triggerLabelPosition = "left",
    triggerShowValue = true,
    triggerShowRemove = false,
  }: {
    popover?: boolean;
    format?: ColorFormat;
    swatches?: boolean;
    hideEyedropper?: boolean;
    size?: "auto" | "default" | "compact";
    triggerLabel?: string;
    triggerLabelPosition?: "left" | "right";
    triggerShowValue?: boolean;
    triggerShowRemove?: boolean;
  } = $props();

  const presets = ["#000000", "#FFFFFF", "#FF3B30", "#F0F0F0", "#E5E5E5", "#D0D0D0", "rgba(0,0,0,0.5)"];
  const shared = $derived({
    defaultValue: "#6B97FF",
    defaultFormat: format,
    swatches: swatches ? presets : undefined,
    hideEyedropper,
    size: size === "auto" ? undefined : size,
  });
</script>

{#key format}
  {#if popover}
    <ColorPickerPopover
      {...shared}
      triggerLabel={triggerLabel || undefined}
      {triggerLabelPosition}
      {triggerShowValue}
      {triggerShowRemove}
    />
  {:else}
    <ColorPicker {...shared} />
  {/if}
{/key}
