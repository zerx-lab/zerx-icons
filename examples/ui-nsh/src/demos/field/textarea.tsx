import { View } from "nsh";
import { Field, FieldDescription, FieldLabel, Textarea } from "zerx-ui-nsh";

export default function TextareaDemo() {
  return (
    <View class="w-96 max-w-full">
      <Field>
        <FieldLabel htmlFor="field-textarea-feedback">Feedback</FieldLabel>
        <Textarea id="field-textarea-feedback" placeholder="What worked, what didn’t?" />
        <FieldDescription>It grows with your text.</FieldDescription>
      </Field>
    </View>
  );
}
