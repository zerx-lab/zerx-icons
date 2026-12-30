import { Checkbox, Field, FieldLabel } from "@zerx-ui/react";
import { useId } from "react";

interface Props {
  indeterminate?: boolean;
  disabled?: boolean;
  invalid?: boolean;
}

export default function Playground({ indeterminate, disabled, invalid }: Props) {
  const id = useId();

  return (
    <Field orientation="horizontal" invalid={invalid || undefined} style={{ width: "fit-content" }}>
      <Checkbox
        id={id}
        indeterminate={indeterminate || undefined}
        disabled={disabled || undefined}
        invalid={invalid || undefined}
      />
      <FieldLabel htmlFor={id}>Remember this device</FieldLabel>
    </Field>
  );
}
