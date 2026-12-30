import { Field, FieldError, FieldLabel, Input } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function ValidationAndErrors() {
  const id = createUniqueId();
  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "16px", width: "384px", "max-width": "100%" }}>
      <Field invalid>
        <FieldLabel for={id}>Work email address</FieldLabel>
        <Input id={id} type="email" defaultValue="ada@anthropic" invalid />
        <FieldError>Enter a valid email address</FieldError>
      </Field>
      <FieldError errors={[{ message: "At least 8 characters" }, { message: "One number" }]} />
    </div>
  );
}
