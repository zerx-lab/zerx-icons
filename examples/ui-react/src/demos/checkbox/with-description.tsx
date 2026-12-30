import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel } from "@zerx-ui/react";
import { useId } from "react";

export default function WithDescription() {
  const id = useId();

  return (
    <Field orientation="horizontal" style={{ width: 320 }}>
      <Checkbox id={id} defaultChecked />
      <FieldContent>
        <FieldLabel htmlFor={id}>Weekly digest</FieldLabel>
        <FieldDescription>A short summary every Monday.</FieldDescription>
      </FieldContent>
    </Field>
  );
}
