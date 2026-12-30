import { View } from "nsh";
import { Field, FieldDescription, FieldLabel, Textarea } from "zerx-ui-nsh";

export default function WithField() {
  return (
    <View class="w-96 max-w-full">
      <Field>
        <FieldLabel htmlFor="textarea-feedback">Feedback</FieldLabel>
        <Textarea id="textarea-feedback" placeholder="What worked, what didn’t?" />
        <FieldDescription>It grows with your text.</FieldDescription>
      </Field>
    </View>
  );
}
