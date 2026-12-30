import { Field, FieldDescription, FieldLabel, Textarea } from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function TextareaDemo() {
  const id = createUniqueId();
  return (
    <div style={{ width: "384px", "max-width": "100%" }}>
      <Field>
        <FieldLabel for={id}>Feedback</FieldLabel>
        <Textarea id={id} placeholder="What worked, what didn’t?" />
        <FieldDescription>It grows with your text.</FieldDescription>
      </Field>
    </div>
  );
}
