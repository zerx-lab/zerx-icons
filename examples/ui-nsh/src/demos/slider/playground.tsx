import { View } from "nsh";
import { Slider } from "zerx-ui-nsh";

interface Props {
  variant?: "pips" | "scrubber";
  label?: string;
  step?: number;
  disabled?: boolean;
  showSteps?: boolean;
  showValue?: boolean;
  valuePosition?: "left" | "right" | "top" | "bottom" | "tooltip";
}

export default function Playground(props: Props) {
  // 只传不等于默认值的属性:传了紧凑版专属属性就用不上默认版了。
  return (
    <View class="w-72 max-w-full">
      <Slider
        defaultValue={50}
        variant={props.variant === "scrubber" ? "scrubber" : undefined}
        label={props.label || undefined}
        step={props.step !== undefined && props.step > 0 && props.step !== 1 ? props.step : undefined}
        disabled={props.disabled ?? false}
        showSteps={props.showSteps || undefined}
        showValue={(props.showValue ?? true) ? undefined : false}
        valuePosition={props.valuePosition === "left" ? undefined : props.valuePosition}
      />
    </View>
  );
}
