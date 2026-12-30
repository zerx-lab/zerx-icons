import { Select, SelectContent, SelectItem, SelectTrigger } from "@zerx-ui/react";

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
    <div style={{ display: "flex", justifyContent: "center", alignItems: "flex-start", height: 388 }}>
      <Select>
        <SelectTrigger aria-label="Time zone" placeholder="Select a time zone" style={{ width: 220 }} />
        <SelectContent>
          {zones.map((zone) => (
            <SelectItem key={zone} value={zone} label={zone} />
          ))}
        </SelectContent>
      </Select>
    </div>
  );
}
