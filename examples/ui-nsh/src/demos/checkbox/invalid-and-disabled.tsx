import { View } from "nsh";
import { Checkbox, Field, FieldContent, FieldError, FieldLabel } from "zerx-ui-nsh";

export default function InvalidAndDisabled() {
  return (
    <View class="w-80 max-w-full gap-5">
      <Field orientation="horizontal" invalid>
        <Checkbox id="checkbox-rules" invalid />
        <FieldContent>
          <FieldLabel htmlFor="checkbox-rules">I accept the community rules</FieldLabel>
          <FieldError>Accept the rules to continue</FieldError>
        </FieldContent>
      </Field>
      <Field orientation="horizontal">
        <Checkbox id="checkbox-required" defaultChecked disabled />
        <FieldLabel htmlFor="checkbox-required">Required by your workspace</FieldLabel>
      </Field>
    </View>
  );
}
