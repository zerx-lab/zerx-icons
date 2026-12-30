import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
} from "@zerx-ui/react";
import { useId } from "react";

export default function Horizontal() {
  const id = useId();
  return (
    <div style={{ width: 448, maxWidth: "100%" }}>
      <Field orientation="horizontal">
        <FieldContent>
          <FieldLabel htmlFor={id}>Language</FieldLabel>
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
