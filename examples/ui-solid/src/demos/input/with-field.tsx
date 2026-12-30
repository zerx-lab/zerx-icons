import { Field, FieldDescription, FieldLabel, Input } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function WithField() {
  const id = createUniqueId();
  return (
    <div style={{ width: "320px", "max-width": "100%" }}>
      <Field>
        <FieldLabel for={id}>Username</FieldLabel>
        <Input id={id} placeholder="ada" />
        <FieldDescription>Choose a unique username for your account.</FieldDescription>
      </Field>
    </div>
  );
}
