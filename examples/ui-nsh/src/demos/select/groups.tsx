import { View } from "nsh";
import { Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator, SelectTrigger } from "zerx-ui-nsh";

export default function Groups() {
  return (
    <View class="flex-1 items-center">
      <Select>
        <SelectTrigger ariaLabel="Deployment region" placeholder="Choose a region" style={{ width: 220 }} />
        <SelectContent>
          <SelectGroup>
            <SelectLabel>Europe</SelectLabel>
            <SelectItem value="fra" label="Frankfurt" />
            <SelectItem value="lhr" label="London" />
            <SelectItem value="arn" label="Stockholm" />
          </SelectGroup>
          <SelectSeparator />
          <SelectGroup>
            <SelectLabel>Americas</SelectLabel>
            <SelectItem value="iad" label="Washington, D.C." />
            <SelectItem value="gru" label="São Paulo" />
          </SelectGroup>
        </SelectContent>
      </Select>
    </View>
  );
}
