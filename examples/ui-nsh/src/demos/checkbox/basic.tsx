import { View } from "nsh";
import { Checkbox, Field, FieldLabel } from "zerx-ui-nsh";

export default function Basic() {
  return (
    <View class="flex-row">
      <Field orientation="horizontal">
        <Checkbox id="checkbox-basic" />
        <FieldLabel htmlFor="checkbox-basic">Remember this device</FieldLabel>
      </Field>
    </View>
  );
}
