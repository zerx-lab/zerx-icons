import { View } from "nsh";
import { Field, FieldError, FieldLabel, Textarea } from "zerx-ui-nsh";

export default function Invalid() {
  return (
    <View class="w-96 max-w-full">
      <Field invalid>
        <FieldLabel htmlFor="textarea-invalid-bio">Bio</FieldLabel>
        <Textarea id="textarea-invalid-bio" defaultValue="Hi" invalid />
        <FieldError>Write at least 20 characters</FieldError>
      </Field>
    </View>
  );
}
