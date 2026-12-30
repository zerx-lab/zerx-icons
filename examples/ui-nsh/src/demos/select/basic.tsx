import { View } from "nsh";
import { Select, SelectContent, SelectItem, SelectTrigger } from "zerx-ui-nsh";

export default function Basic() {
  return (
    // The trigger sits at the top so the list opens downward inside the demo.
    <View class="flex-1 items-center">
      <Select>
        <SelectTrigger ariaLabel="Fruit" placeholder="Pick a fruit" style={{ width: 200 }} />
        <SelectContent>
          <SelectItem value="apple" label="Apple" />
          <SelectItem value="banana" label="Banana" />
          <SelectItem value="cherry" label="Cherry" />
          <SelectItem value="mango" label="Mango" />
          <SelectItem value="pear" label="Pear" />
        </SelectContent>
      </Select>
    </View>
  );
}
