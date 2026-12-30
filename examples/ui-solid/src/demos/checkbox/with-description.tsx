import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function WithDescription() {
  const id = createUniqueId();

  return (
    <Field orientation="horizontal" style={{ width: "320px" }}>
      <Checkbox id={id} defaultChecked />
      <FieldContent>
        <FieldLabel htmlFor={id}>Weekly digest</FieldLabel>
        <FieldDescription>A short summary every Monday.</FieldDescription>
      </FieldContent>
    </Field>
  );
}
