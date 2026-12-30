import { View } from "nsh";
import { Field, FieldDescription, FieldLabel, NumberField } from "zerx-ui-nsh";

export default function WithField() {
  return (
    <View class="w-44">
      <Field>
        <FieldLabel htmlFor="number-field-seats">Seats</FieldLabel>
        <NumberField id="number-field-seats" defaultValue={5} min={1} max={50} />
        <FieldDescription>One seat per person who edits.</FieldDescription>
      </Field>
    </View>
  );
}
