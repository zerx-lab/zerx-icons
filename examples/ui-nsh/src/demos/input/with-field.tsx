import { View } from "nsh";
import { Field, FieldDescription, FieldLabel, Input } from "zerx-ui-nsh";

export default function WithField() {
  return (
    <View class="w-80 max-w-full">
      <Field>
        <FieldLabel htmlFor="input-username">Username</FieldLabel>
        <Input id="input-username" placeholder="ada" />
        <FieldDescription>Choose a unique username for your account.</FieldDescription>
      </Field>
    </View>
  );
}
