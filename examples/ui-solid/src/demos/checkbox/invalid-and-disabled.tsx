import { Checkbox, Field, FieldContent, FieldError, FieldLabel } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function InvalidAndDisabled() {
  const rules = createUniqueId();
  const required = createUniqueId();

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "20px", width: "320px" }}>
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
