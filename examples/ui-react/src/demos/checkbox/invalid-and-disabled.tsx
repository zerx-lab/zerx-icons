import { Checkbox, Field, FieldContent, FieldError, FieldLabel } from "@zerx-ui/react";
import { useId } from "react";

export default function InvalidAndDisabled() {
  const rules = useId();
  const required = useId();

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 20, width: 320 }}>
      <Field orientation="horizontal" invalid>
        <Checkbox id={rules} invalid />
        <FieldContent>
          <FieldLabel htmlFor={rules}>I accept the community rules</FieldLabel>
          <FieldError>Accept the rules to continue</FieldError>
        </FieldContent>
      </Field>
      <Field orientation="horizontal">
        <Checkbox id={required} defaultChecked disabled />
        <FieldLabel htmlFor={required}>Required by your workspace</FieldLabel>
      </Field>
    </div>
  );
}
