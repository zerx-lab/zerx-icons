import { Select, SelectContent, SelectItem, SelectTrigger, type SelectVariant } from "@zerx-ui/solid";
import { For } from "solid-js";

const variants: SelectVariant[] = ["bordered", "borderless"];

export default function Variants() {
  return (
    <div
      style={{
        display: "flex",
        "flex-wrap": "wrap",
        "justify-content": "center",
        "align-items": "flex-start",
        gap: "16px",
        height: "188px",
      }}
    >
      <For each={variants}>
        {(variant) => (
          <Select defaultValue="weekly">
            <SelectTrigger variant={variant} aria-label={`Digest frequency, ${variant}`} style={{ width: "180px" }} />
            <SelectContent>
              <SelectItem value="daily" label="Daily" />
              <SelectItem value="weekly" label="Weekly" />
              <SelectItem value="monthly" label="Monthly" />
            </SelectContent>
          </Select>
        )}
      </For>
    </div>
  );
}
