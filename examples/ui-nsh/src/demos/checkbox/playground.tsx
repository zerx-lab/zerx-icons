import { View } from "nsh";
import { Checkbox, Field, FieldLabel } from "zerx-ui-nsh";

interface Props {
  indeterminate?: boolean;
  disabled?: boolean;
  invalid?: boolean;
}

export default function Playground(props: Props) {
  return (
    <View class="flex-row">
      <Field orientation="horizontal" invalid={props.invalid ?? false}>
        <Checkbox
          id="checkbox-playground"
          indeterminate={props.indeterminate ?? false}
          disabled={props.disabled ?? false}
          invalid={props.invalid ?? false}
        />
        <FieldLabel htmlFor="checkbox-playground">Remember this device</FieldLabel>
      </Field>
    </View>
  );
}
