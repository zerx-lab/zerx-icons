import { Slider, type SliderValuePosition, type SliderVariant } from "@zerx-ui/solid";

interface Props {
  variant?: SliderVariant;
  label?: string;
  step?: number;
  disabled?: boolean;
  showSteps?: boolean;
  showValue?: boolean;
  valuePosition?: SliderValuePosition;
}

export default function Playground(props: Props) {
  // 只传不等于默认值的属性:传了紧凑版专属属性就用不上默认版了。
  return (
    <div style={{ width: "288px" }}>
      <Slider
        defaultValue={50}
        variant={props.variant === "scrubber" ? "scrubber" : undefined}
        label={props.label || undefined}
        step={props.step !== undefined && props.step > 0 && props.step !== 1 ? props.step : undefined}
        disabled={props.disabled || undefined}
        showSteps={props.showSteps || undefined}
        showValue={props.showValue === false ? false : undefined}
        valuePosition={props.valuePosition === "left" ? undefined : props.valuePosition}
      />
    </div>
  );
}
