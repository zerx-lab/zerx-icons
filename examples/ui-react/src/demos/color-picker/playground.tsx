import { ColorPicker, ColorPickerPopover, type ColorFormat } from "@zerx-ui/react";

interface Props {
  popover?: boolean;
  format?: ColorFormat;
  swatches?: boolean;
  hideEyedropper?: boolean;
  size?: "auto" | "default" | "compact";
  triggerLabel?: string;
  triggerLabelPosition?: "left" | "right";
  triggerShowValue?: boolean;
  triggerShowRemove?: boolean;
}

const presets = ["#000000", "#FFFFFF", "#FF3B30", "#F0F0F0", "#E5E5E5", "#D0D0D0", "rgba(0,0,0,0.5)"];

export default function Playground({
  popover = false,
  format = "hex",
  swatches = false,
  hideEyedropper = false,
  size = "auto",
  triggerLabel = "Fill",
  triggerLabelPosition = "left",
  triggerShowValue = true,
  triggerShowRemove = false,
}: Props) {
  const shared = {
    defaultValue: "#6B97FF",
    defaultFormat: format,
    swatches: swatches ? presets : undefined,
    hideEyedropper,
    size: size === "auto" ? undefined : size,
  };
  return popover ? (
    <ColorPickerPopover
      key={format}
      {...shared}
      triggerLabel={triggerLabel || undefined}
      triggerLabelPosition={triggerLabelPosition}
      triggerShowValue={triggerShowValue}
      triggerShowRemove={triggerShowRemove}
    />
  ) : (
    <ColorPicker key={format} {...shared} />
  );
}
