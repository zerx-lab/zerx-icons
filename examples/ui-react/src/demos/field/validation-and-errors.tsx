import { Field, FieldError, FieldLabel, Input } from "@zerx-ui/react";
import { useId } from "react";

export default function ValidationAndErrors() {
  const id = useId();
  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 16, width: 384, maxWidth: "100%" }}>
      <Field invalid>
        <FieldLabel htmlFor={id}>Work email address</FieldLabel>
        <Input id={id} type="email" defaultValue="ada@anthropic" invalid />
        <FieldError>Enter a valid email address</FieldError>
      </Field>
      <FieldError errors={[{ message: "At least 8 characters" }, { message: "One number" }]} />
    </div>
  );
}
