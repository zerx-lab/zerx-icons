import { Field, FieldDescription, FieldLabel, NumberField } from "@zerx-ui/react";
import { useId } from "react";

export default function WithField() {
  const id = useId();
  return (
    <div style={{ width: 176 }}>
      <Field>
        <FieldLabel htmlFor={id}>Seats</FieldLabel>
        <NumberField id={id} defaultValue={5} min={1} max={50} />
        <FieldDescription>One seat per person who edits.</FieldDescription>
      </Field>
    </div>
  );
}
