import { View } from "nsh";
import { Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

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
    <View class="flex-1 items-center">
      <Select>
        <SelectTrigger ariaLabel="Time zone" placeholder="Select a time zone" style={{ width: 220 }} />
        <SelectContent>
          {zones.map((zone) => (
            <SelectItem value={zone} label={zone} />
          ))}
        </SelectContent>
      </Select>
    </View>
  );
}
