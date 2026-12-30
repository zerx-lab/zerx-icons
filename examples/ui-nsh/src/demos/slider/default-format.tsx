import { Text, View } from "nsh";
import { Slider } from "zerx-ui-nsh";

const levels = ["Off", "Low", "Medium", "High", "Ultra"];

export default function DefaultFormat() {
  return (
    <View class="w-72 max-w-full">
      <Slider
        size="default"
        label="Quality"
        min={0}
        max={4}
        defaultValue={2}
        formatValue={(value) => <Text>{levels[value] ?? String(value)}</Text>}
      />
    </View>
  );
}
