import { Select, SelectContent, SelectItem, SelectTrigger, type SelectVariant } from "@zerx-ui/react";

const variants: SelectVariant[] = ["bordered", "borderless"];

export default function Variants() {
  return (
    <div style={{ display: "flex", flexWrap: "wrap", justifyContent: "center", alignItems: "flex-start", gap: 16, height: 188 }}>
      {variants.map((variant) => (
        <Select key={variant} defaultValue="weekly">
          <SelectTrigger variant={variant} aria-label={`Digest frequency, ${variant}`} style={{ width: 180 }} />
          <SelectContent>
            <SelectItem value="daily" label="Daily" />
            <SelectItem value="weekly" label="Weekly" />
            <SelectItem value="monthly" label="Monthly" />
          </SelectContent>
        </Select>
      ))}
    </div>
  );
}
