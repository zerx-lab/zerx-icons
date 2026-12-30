import { Checkbox, Field, FieldLabel } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function Basic() {
  const id = createUniqueId();

  return (
    <Field orientation="horizontal" style={{ width: "fit-content" }}>
      <Checkbox id={id} />
      <FieldLabel htmlFor={id}>Remember this device</FieldLabel>
    </Field>
  );
}
