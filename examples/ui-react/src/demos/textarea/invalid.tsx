import { Field, FieldError, FieldLabel, Textarea } from "@zerx-ui/react";
import { useId } from "react";

export default function Invalid() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <Field invalid>
        <FieldLabel htmlFor={id}>Bio</FieldLabel>
        <Textarea id={id} defaultValue="Hi" invalid />
        <FieldError>Write at least 20 characters</FieldError>
      </Field>
    </div>
  );
}
