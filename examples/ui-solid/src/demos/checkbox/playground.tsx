import { Checkbox, Field, FieldLabel } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

interface Props {
  indeterminate?: boolean;
  disabled?: boolean;
  invalid?: boolean;
}

export default function Playground(props: Props) {
  const id = createUniqueId();

  return (
    <Field orientation="horizontal" invalid={props.invalid || undefined} style={{ width: "fit-content" }}>
      <Checkbox
        id={id}
        indeterminate={props.indeterminate || undefined}
        disabled={props.disabled || undefined}
        invalid={props.invalid || undefined}
      />
      <FieldLabel htmlFor={id}>Remember this device</FieldLabel>
    </Field>
  );
}
