import { Slider, type SliderValuePosition, type SliderVariant } from "@zerx-ui/react";

interface Props {
  variant?: SliderVariant;
  label?: string;
  step?: number;
  disabled?: boolean;
  showSteps?: boolean;
  showValue?: boolean;
  valuePosition?: SliderValuePosition;
}

export default function Playground({
  variant = "pips",
  label = "",
  step = 1,
  disabled,
  showSteps,
  showValue = true,
  valuePosition = "left",
}: Props) {
  // 只传不等于默认值的属性:传了紧凑版专属属性就用不上默认版了。
  return (
    <div style={{ width: 288 }}>
      <Slider
        defaultValue={50}
        variant={variant === "pips" ? undefined : variant}
        label={label || undefined}
        step={step > 0 && step !== 1 ? step : undefined}
        disabled={disabled || undefined}
        showSteps={showSteps || undefined}
        showValue={showValue ? undefined : false}
        valuePosition={valuePosition === "left" ? undefined : valuePosition}
      />
    </div>
  );
}
