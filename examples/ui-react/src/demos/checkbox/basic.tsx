import { Checkbox, Field, FieldLabel } from "@zerx-ui/react";
import { useId } from "react";

export default function Basic() {
  const id = useId();

  return (
    <Field orientation="horizontal" style={{ width: "fit-content" }}>
      <Checkbox id={id} />
      <FieldLabel htmlFor={id}>Remember this device</FieldLabel>
    </Field>
  );
}
