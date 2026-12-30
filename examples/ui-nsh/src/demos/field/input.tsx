import { View } from "nsh";
import { Field, FieldDescription, FieldLabel, Input } from "zerx-ui-nsh";

export default function InputDemo() {
  return (
    <View class="w-96 max-w-full">
      <Field>
        <FieldLabel htmlFor="field-input-username">Username</FieldLabel>
        <Input id="field-input-username" placeholder="ada" />
        <FieldDescription>Choose a unique username for your account.</FieldDescription>
      </Field>
    </View>
  );
}
