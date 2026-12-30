import { Button, Field, FieldGroup, FieldLabel, FieldSeparator, Input } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function Separator() {
  const id = createUniqueId();
  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <FieldGroup>
        <Field>
          <FieldLabel for={id}>Work email</FieldLabel>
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
