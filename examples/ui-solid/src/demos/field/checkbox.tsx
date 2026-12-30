import { Checkbox, Field, FieldContent, FieldDescription, FieldLabel, FieldLegend, FieldSet } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function CheckboxDemo() {
  const id = createUniqueId();
  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <FieldSet>
        <FieldLegend variant="label">Notify me about</FieldLegend>
        <Field orientation="horizontal">
          <Checkbox id={`${id}-replies`} defaultChecked />
          <FieldLabel for={`${id}-replies`}>Replies to my comments</FieldLabel>
        </Field>
        <Field orientation="horizontal">
          <Checkbox id={`${id}-mentions`} />
          <FieldContent>
            <FieldLabel for={`${id}-mentions`}>Mentions</FieldLabel>
            <FieldDescription>Only from people in your workspace.</FieldDescription>
          </FieldContent>
        </Field>
      </FieldSet>
    </div>
  );
}
