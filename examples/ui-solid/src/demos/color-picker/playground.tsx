import { ColorPicker, ColorPickerPopover, type ColorFormat } from "@zerx-ui/solid";
import { mergeProps, Show } from "solid-js";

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

export default function Playground(input: Props) {
  const props = mergeProps(
    {
      popover: false,
      format: "hex" as const,
      swatches: false,
      hideEyedropper: false,
      size: "auto" as const,
      triggerLabel: "Fill",
      triggerLabelPosition: "left" as const,
      triggerShowValue: true,
      triggerShowRemove: false,
    },
    input,
  );
  // 默认格式只在挂载时读,换格式要换实例。
  return (
    <Show when={props.format} keyed>
      {(format) => {
        const shared = () => ({
          defaultValue: "#6B97FF",
          defaultFormat: format,
          swatches: props.swatches ? presets : undefined,
          hideEyedropper: props.hideEyedropper,
          size: props.size === "auto" ? undefined : props.size,
        });
        return (
          <Show when={props.popover} fallback={<ColorPicker {...shared()} />}>
            <ColorPickerPopover
              {...shared()}
              triggerLabel={props.triggerLabel || undefined}
              triggerLabelPosition={props.triggerLabelPosition}
              triggerShowValue={props.triggerShowValue}
              triggerShowRemove={props.triggerShowRemove}
            />
          </Show>
        );
      }}
    </Show>
  );
}
