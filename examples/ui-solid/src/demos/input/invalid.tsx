import { Field, FieldError, FieldLabel, Input } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function Invalid() {
  const id = createUniqueId();
  return (
    <div style={{ width: "320px", "max-width": "100%" }}>
      <Field invalid>
        <FieldLabel for={id}>Work email address</FieldLabel>
        <Input id={id} type="email" defaultValue="ada@anthropic" invalid />
        <FieldError>Enter a valid email address</FieldError>
      </Field>
    </div>
  );
}
