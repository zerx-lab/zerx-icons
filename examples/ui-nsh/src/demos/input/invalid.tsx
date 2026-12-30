import { View } from "nsh";
import { Field, FieldError, FieldLabel, Input } from "zerx-ui-nsh";

export default function Invalid() {
  return (
    <View class="w-80 max-w-full">
      <Field invalid>
        <FieldLabel htmlFor="input-invalid-email">Work email address</FieldLabel>
        <Input id="input-invalid-email" type="email" defaultValue="ada@anthropic" invalid />
        <FieldError>Enter a valid email address</FieldError>
      </Field>
    </View>
  );
}
