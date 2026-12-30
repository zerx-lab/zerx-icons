import { View } from "nsh";
import { Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

export default function Disabled() {
  return (
    <View class="flex-1 flex-row flex-wrap items-start justify-center gap-4">
      <Select defaultValue="team" disabled>
        <SelectTrigger ariaLabel="Plan, locked" style={{ width: 180 }} />
        <SelectContent>
          <SelectItem value="team" label="Team" />
        </SelectContent>
      </Select>
      <Select>
        <SelectTrigger ariaLabel="Plan" placeholder="Choose a plan" style={{ width: 180 }} />
        <SelectContent>
          <SelectItem value="free" label="Free" />
          <SelectItem value="pro" label="Pro" />
          <SelectItem value="enterprise" label="Enterprise" disabled />
        </SelectContent>
      </Select>
    </View>
  );
}
