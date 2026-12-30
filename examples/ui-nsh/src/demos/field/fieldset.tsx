import { View } from "nsh";
import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet, Input } from "zerx-ui-nsh";

export default function Fieldset() {
  return (
    <View class="w-96 max-w-full">
      <FieldSet>
        <FieldLegend>Address</FieldLegend>
        <FieldDescription>We need your address to deliver your order.</FieldDescription>
        <FieldGroup>
          <Field>
            <FieldLabel htmlFor="field-set-street">Street address</FieldLabel>
            <Input id="field-set-street" placeholder="123 Main St" />
          </Field>
          <View class="grid grid-cols-2 gap-4">
            <Field>
              <FieldLabel htmlFor="field-set-city">City</FieldLabel>
              <Input id="field-set-city" placeholder="Paris" />
            </Field>
            <Field>
              <FieldLabel htmlFor="field-set-postal">Postal code</FieldLabel>
              <Input id="field-set-postal" placeholder="75001" />
            </Field>
          </View>
        </FieldGroup>
      </FieldSet>
    </View>
  );
}
