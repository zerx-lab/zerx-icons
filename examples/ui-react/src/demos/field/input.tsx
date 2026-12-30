import { Field, FieldDescription, FieldLabel, Input } from "@zerx-ui/react";
import { useId } from "react";

export default function InputDemo() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <Field>
        <FieldLabel htmlFor={id}>Username</FieldLabel>
        <Input id={id} placeholder="ada" />
        <FieldDescription>Choose a unique username for your account.</FieldDescription>
      </Field>
    </div>
  );
}
