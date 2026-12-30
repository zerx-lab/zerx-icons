import { Text, View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function Scrubber() {
  return (
    <View class="w-72 max-w-full">
      <Slider
        size="default"
        variant="scrubber"
        label="Volume"
        defaultValue={50}
        formatValue={(value) => <Text>{`${value}%`}</Text>}
      />
    </View>
  );
}
