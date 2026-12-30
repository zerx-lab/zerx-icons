import { NumberField } from "@zerx-ui/solid";
import { mergeProps } from "solid-js";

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

export default function Playground(input: Props) {
  const props = mergeProps({ size: "default" as const, min: 0, max: 100, step: 1, steppers: true }, input);

  return (
    <div style={{ width: "176px" }}>
      <NumberField
        size={props.size}
        defaultValue={10}
        min={props.min}
        max={props.max}
        step={props.step}
        steppers={props.steppers}
        invalid={props.invalid}
        disabled={props.disabled}
        readOnly={props.readOnly}
        ariaLabel="Value"
      />
    </div>
  );
}
