import { View } from "nsh";
import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel } from "zerx-ui-nsh";

export default function WithDescription() {
  return (
    <View class="w-80 max-w-full">
      <Field orientation="horizontal">
        <Checkbox id="checkbox-digest" defaultChecked />
        <FieldContent>
          <FieldLabel htmlFor="checkbox-digest">Weekly digest</FieldLabel>
          <FieldDescription>A short summary every Monday.</FieldDescription>
        </FieldContent>
      </Field>
    </View>
  );
}
