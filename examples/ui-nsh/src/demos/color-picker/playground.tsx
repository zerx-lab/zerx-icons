import { ColorPicker, ColorPickerPopover, type ColorFormat } from "zerx-ui-nsh";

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

export default function Playground(props: Props) {
  const size = () => (props.size && props.size !== "auto" ? props.size : undefined);
  const view = () => {
    const format = props.format ?? "hex";
    return props.popover ? (
      <ColorPickerPopover
        defaultValue="#6B97FF"
        defaultFormat={format}
        swatches={props.swatches ? presets : undefined}
        hideEyedropper={props.hideEyedropper ?? false}
        size={size()}
        triggerLabel={props.triggerLabel ?? "Fill"}
        triggerLabelPosition={props.triggerLabelPosition ?? "left"}
        triggerShowValue={props.triggerShowValue ?? true}
        triggerShowRemove={props.triggerShowRemove ?? false}
      />
    ) : (
      <ColorPicker
        defaultValue="#6B97FF"
        defaultFormat={format}
        swatches={props.swatches ? presets : undefined}
        hideEyedropper={props.hideEyedropper ?? false}
        size={size()}
      />
    );
  };
  return view();
}
