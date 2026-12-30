import { Button, Field, FieldGroup, FieldLabel, FieldSeparator, Input } from "@zerx-ui/react";
import { useId } from "react";

export default function Separator() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <FieldGroup>
        <Field>
          <FieldLabel htmlFor={id}>Work email</FieldLabel>
          <Input id={id} type="email" placeholder="you@company.com" />
        </Field>
        <FieldSeparator>Or continue with</FieldSeparator>
        <Button variant="secondary" style={{ width: "100%" }}>
          Continue with SSO
        </Button>
      </FieldGroup>
    </div>
  );
}
