import { Field, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldSet, Input } from "@zerx-ui/react";
import { useId } from "react";

export default function Fieldset() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <FieldSet>
        <FieldLegend>Address</FieldLegend>
        <FieldDescription>We need your address to deliver your order.</FieldDescription>
        <FieldGroup>
          <Field>
            <FieldLabel htmlFor={`${id}-street`}>Street address</FieldLabel>
            <Input id={`${id}-street`} placeholder="123 Main St" />
          </Field>
          <div style={{ display: "grid", gridTemplateColumns: "1fr 1fr", gap: 16 }}>
            <Field>
              <FieldLabel htmlFor={`${id}-city`}>City</FieldLabel>
              <Input id={`${id}-city`} placeholder="Paris" />
            </Field>
            <Field>
              <FieldLabel htmlFor={`${id}-postal`}>Postal code</FieldLabel>
              <Input id={`${id}-postal`} placeholder="75001" />
            </Field>
          </div>
        </FieldGroup>
      </FieldSet>
    </div>
  );
}
