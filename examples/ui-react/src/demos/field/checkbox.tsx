import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel, FieldLegend, FieldSet } from "@zerx-ui/react";
import { useId } from "react";

export default function CheckboxDemo() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <FieldSet>
        <FieldLegend variant="label">Notify me about</FieldLegend>
        <Field orientation="horizontal">
          <Checkbox id={`${id}-replies`} defaultChecked />
          <FieldLabel htmlFor={`${id}-replies`}>Replies to my comments</FieldLabel>
        </Field>
        <Field orientation="horizontal">
          <Checkbox id={`${id}-mentions`} />
          <FieldContent>
            <FieldLabel htmlFor={`${id}-mentions`}>Mentions</FieldLabel>
            <FieldDescription>Only from people in your workspace.</FieldDescription>
          </FieldContent>
        </Field>
      </FieldSet>
    </div>
  );
}
