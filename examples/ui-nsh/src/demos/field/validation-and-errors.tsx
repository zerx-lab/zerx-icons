import { View } from "nsh";
import { Field, FieldError, FieldLabel, Input } from "zerx-ui-nsh";

export default function ValidationAndErrors() {
  return (
    <View class="w-96 max-w-full gap-4">
      <Field invalid>
        <FieldLabel htmlFor="field-validation-email">Work email address</FieldLabel>
        <Input id="field-validation-email" type="email" defaultValue="ada@anthropic" invalid />
        <FieldError>Enter a valid email address</FieldError>
      </Field>
      <FieldError errors={[{ message: "At least 8 characters" }, { message: "One number" }]} />
    </View>
  );
}
