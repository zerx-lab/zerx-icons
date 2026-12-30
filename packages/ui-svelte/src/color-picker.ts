import type { ColorFormat, ColorSwatchItem, ParsedColor } from "@zerx-ui/core/color-picker";
import type { HTMLAttributes, HTMLButtonAttributes } from "svelte/elements";

export { default as ColorPicker } from "./ColorPicker.svelte";
export { default as ColorPickerPopover } from "./ColorPickerPopover.svelte";
export { default as ColorSwatch } from "./ColorSwatch.svelte";
export { default as ColorTile } from "./ColorTile.svelte";
export type { ColorFormat, ColorSwatchItem, ParsedColor };

interface ColorOptions {
  value?: string;
  defaultValue?: string;
  onValueChange?: (value: string, parsed: ParsedColor) => void;
  format?: ColorFormat;
  defaultFormat?: ColorFormat;
  onFormatChange?: (format: ColorFormat) => void;
}

interface PanelOptions {
  swatches?: ColorSwatchItem[];
  hideEyedropper?: boolean;
  formatOpen?: boolean;
  defaultFormatOpen?: boolean;
  size?: "default" | "compact";
}

export type ColorPickerProps = Omit<HTMLAttributes<HTMLDivElement>, "defaultValue" | "onchange" | "children"> &
  ColorOptions &
  PanelOptions & { ref?: HTMLDivElement | null };

export type ColorPickerPopoverProps = Omit<HTMLButtonAttributes, "value" | "defaultValue" | "onchange" | "children"> &
  ColorOptions &
  PanelOptions & {
    triggerLabel?: string;
    triggerLabelPosition?: "left" | "right";
    triggerShowValue?: boolean;
    triggerShowRemove?: boolean;
    onTriggerRemove?: () => void;
    open?: boolean;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
    ref?: HTMLButtonElement | null;
  };

export type ColorSwatchProps = Omit<HTMLButtonAttributes, "color" | "children"> & {
  color: string;
  size?: number;
  selected?: boolean;
  ref?: HTMLButtonElement | null;
};

export type ColorTileProps = Omit<HTMLAttributes<HTMLSpanElement>, "color" | "children"> & {
  color: string;
  size?: number;
  ref?: HTMLSpanElement | null;
};
