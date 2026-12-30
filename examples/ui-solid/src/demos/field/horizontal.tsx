import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
} from "@zerx-ui/solid";
import { createUniqueId } from "solid-js";

export default function Horizontal() {
  const id = createUniqueId();
  return (
    <div style={{ width: "448px", "max-width": "100%" }}>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel for={id}>Language</FieldLabel>
          <FieldDescription>Used across the app and in emails.</FieldDescription>
        </FieldContent>
        <Select defaultValue="en">
          <SelectTrigger id={id} />
          <SelectContent>
            <SelectItem value="en" label="English" />
            <SelectItem value="fr" label="Français" />
          </SelectContent>
        </Select>
      </Field>
    </div>
  );
}
