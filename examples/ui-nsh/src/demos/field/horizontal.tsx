import { View } from "nsh";
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
} from "zerx-ui-nsh";

export default function Horizontal() {
  return (
    <View class="w-[448px] max-w-full">
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel htmlFor="field-horizontal-language">Language</FieldLabel>
          <FieldDescription>Used across the app and in emails.</FieldDescription>
        </FieldContent>
        <Select defaultValue="en">
          <SelectTrigger id="field-horizontal-language" />
          <SelectContent>
            <SelectItem value="en" label="English" />
            <SelectItem value="fr" label="Français" />
          </SelectContent>
        </Select>
      </Field>
    </View>
  );
}
