import { Field, FieldDescription, FieldLabel, Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/react";
import { useId } from "react";

export default function SelectDemo() {
  const id = useId();
  return (
    <div style={{ width: 384, maxWidth: "100%" }}>
      <Field>
        <FieldLabel htmlFor={id}>Department</FieldLabel>
        <Select>
          <SelectTrigger id={id} placeholder="Choose a department" style={{ width: "100%" }} />
          <SelectContent>
            <SelectItem value="design" label="Design" />
            <SelectItem value="engineering" label="Engineering" />
            <SelectItem value="research" label="Research" />
          </SelectContent>
        </Select>
        <FieldDescription>Where you spend most of your week.</FieldDescription>
      </Field>
    </div>
  );
}
