import { View } from "nsh";
import { Field, FieldDescription, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

export default function SelectDemo() {
  return (
    <View class="w-96 max-w-full">
      <Field>
        <FieldLabel htmlFor="field-select-department">Department</FieldLabel>
        <Select>
          <SelectTrigger id="field-select-department" placeholder="Choose a department" />
          <SelectContent>
            <SelectItem value="design" label="Design" />
            <SelectItem value="engineering" label="Engineering" />
            <SelectItem value="research" label="Research" />
          </SelectContent>
        </Select>
        <FieldDescription>Where you spend most of your week.</FieldDescription>
      </Field>
    </View>
  );
}
