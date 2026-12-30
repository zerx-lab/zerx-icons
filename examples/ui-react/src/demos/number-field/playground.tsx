import { NumberField } from "@zerx-ui/react";

interface Props {
  size?: "default" | "compact";
  min?: number;
  max?: number;
  step?: number;
  steppers?: boolean;
  invalid?: boolean;
  disabled?: boolean;
  readOnly?: boolean;
}

export default function Playground({
  size = "default",
  min = 0,
  max = 100,
  step = 1,
  steppers = true,
  invalid = false,
  disabled = false,
  readOnly = false,
}: Props) {
  return (
    <div style={{ width: 176 }}>
      <NumberField
        size={size}
        defaultValue={10}
        min={min}
        max={max}
        step={step}
        steppers={steppers}
        invalid={invalid}
        disabled={disabled}
        readOnly={readOnly}
        ariaLabel="Value"
      />
    </div>
  );
}
