import { View } from "nsh";
import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel, FieldLegend, FieldSet } from "zerx-ui-nsh";

export default function CheckboxDemo() {
  return (
    <View class="w-96 max-w-full">
      <FieldSet>
        <FieldLegend variant="label">Notify me about</FieldLegend>
        <Field orientation="horizontal">
          <Checkbox id="field-checkbox-replies" defaultChecked />
          <FieldLabel htmlFor="field-checkbox-replies">Replies to my comments</FieldLabel>
        </Field>
        <Field orientation="horizontal">
          <Checkbox id="field-checkbox-mentions" />
          <FieldContent>
            <FieldLabel htmlFor="field-checkbox-mentions">Mentions</FieldLabel>
            <FieldDescription>Only from people in your workspace.</FieldDescription>
          </FieldContent>
        </Field>
      </FieldSet>
    </View>
  );
}
