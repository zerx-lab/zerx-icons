import { View } from "nsh";
import { NumberField } from "zerx-ui-nsh";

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

export default function Playground(props: Props) {
  return (
    <View class="w-44">
      <NumberField
        size={props.size ?? "default"}
        defaultValue={10}
        min={props.min ?? 0}
        max={props.max ?? 100}
        step={props.step ?? 1}
        steppers={props.steppers ?? true}
        invalid={props.invalid ?? false}
        disabled={props.disabled ?? false}
        readOnly={props.readOnly ?? false}
        ariaLabel="Value"
      />
    </View>
  );
}
