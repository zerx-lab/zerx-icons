import { View } from "nsh";
import { Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

const variants = ["bordered", "borderless"] as const;

export default function Variants() {
  return (
    <View class="flex-1 flex-row flex-wrap items-start justify-center gap-4">
      {variants.map((variant) => (
        <Select defaultValue="weekly">
          <SelectTrigger variant={variant} ariaLabel={`Digest frequency, ${variant}`} style={{ width: 180 }} />
          <SelectContent>
            <SelectItem value="daily" label="Daily" />
            <SelectItem value="weekly" label="Weekly" />
            <SelectItem value="monthly" label="Monthly" />
          </SelectContent>
        </Select>
      ))}
    </View>
  );
}
