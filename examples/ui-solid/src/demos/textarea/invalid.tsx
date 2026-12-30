import { Field, FieldError, FieldLabel, Textarea } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function Invalid() {
  const id = createUniqueId();
  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <Field invalid>
        <FieldLabel for={id}>Bio</FieldLabel>
        <Textarea id={id} defaultValue="Hi" invalid />
        <FieldError>Write at least 20 characters</FieldError>
      </Field>
    </div>
  );
}
