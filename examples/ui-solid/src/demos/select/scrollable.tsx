import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/solid";
import { For } from "solid-js";

const zones = [
  "Honolulu",
  "Anchorage",
  "Los Angeles",
  "Denver",
  "Chicago",
  "New York",
  "São Paulo",
  "London",
  "Berlin",
  "Cairo",
  "Dubai",
  "Mumbai",
  "Bangkok",
  "Singapore",
  "Tokyo",
  "Auckland",
];

export default function Scrollable() {
  return (
    <div style={{ display: "flex", "justify-content": "center", "align-items": "flex-start", height: "388px" }}>
      <Select>
        <SelectTrigger aria-label="Time zone" placeholder="Select a time zone" style={{ width: "220px" }} />
        <SelectContent>
          <For each={zones}>{(zone) => <SelectItem value={zone} label={zone} />}</For>
        </SelectContent>
      </Select>
    </div>
  );
}
