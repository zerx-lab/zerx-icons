import { Field, FieldDescription, FieldLabel, Textarea } from "@zerx-ui/react";
import { useId } from "react";

export default function TextareaDemo() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <Field>
        <FieldLabel htmlFor={id}>Feedback</FieldLabel>
        <Textarea id={id} placeholder="What worked, what didn’t?" />
        <FieldDescription>It grows with your text.</FieldDescription>
      </Field>
    </div>
  );
}
