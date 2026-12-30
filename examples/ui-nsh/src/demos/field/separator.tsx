import { View } from "nsh";
import { Button, Field, FieldGroup, FieldLabel, FieldSeparator, Input } from "zerx-ui-nsh";

export default function Separator() {
  return (
    <View class="w-96 max-w-full">
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor="field-separator-email">Work email</FieldLabel>
          <Input id="field-separator-email" type="email" placeholder="you@company.com" />
        </Field>
        <FieldSeparator>Or continue with</FieldSeparator>
        <Button variant="secondary">Continue with SSO</Button>
      </FieldGroup>
    </View>
  );
}
