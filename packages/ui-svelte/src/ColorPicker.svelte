<script lang="ts">
  import { defaultColor, type ColorFormat } from "@zerx-ui/core/color-picker";
  import { untrack } from "svelte";
  import { controllable } from "./adapter.svelte";
  import { createColor } from "./color-picker.svelte";
  import type { ColorPickerProps } from "./color-picker";
  import ColorPickerPanel from "./ColorPickerPanel.svelte";

  let {
    value = $bindable(),
    defaultValue = defaultColor,
    onValueChange,
    format = $bindable(),
    defaultFormat = "hex",
    onFormatChange,
    ref = $bindable(),
    ...rest
  }: ColorPickerProps = $props();

  const initialFormat = untrack(() => defaultFormat);
  const shownFormat = controllable<ColorFormat>(
    () => format,
    (next) => {
      format = next;
    },
    () => initialFormat,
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
</script>

<ColorPickerPanel bind:ref {...rest} state={color} />
