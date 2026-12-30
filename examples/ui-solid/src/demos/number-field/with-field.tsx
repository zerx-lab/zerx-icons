import { Field, FieldDescription, FieldLabel, NumberField } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function WithField() {
  const id = createUniqueId();
  return (
    <div style={{ width: "176px" }}>
      <Field>
        <FieldLabel for={id}>Seats</FieldLabel>
        <NumberField id={id} defaultValue={5} min={1} max={50} />
        <FieldDescription>One seat per person who edits.</FieldDescription>
      </Field>
    </div>
  );
}
