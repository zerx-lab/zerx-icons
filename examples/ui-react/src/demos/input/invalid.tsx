import { Field, FieldError, FieldLabel, Input } from "@zerx-ui/react";
import { useId } from "react";

export default function Invalid() {
  const id = useId();
  return (
    <div style={{ width: 320, maxWidth: "100%" }}>
      <Field invalid>
        <FieldLabel htmlFor={id}>Work email address</FieldLabel>
        <Input id={id} type="email" defaultValue="ada@anthropic" invalid />
        <FieldError>Enter a valid email address</FieldError>
      </Field>
    </div>
  );
}
