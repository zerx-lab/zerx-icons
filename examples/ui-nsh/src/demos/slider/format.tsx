import { Text, View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function Format() {
  return (
    <View class="w-72 max-w-full">
      <Slider size="compact" label="Opacity" defaultValue={75} formatValue={(value) => <Text>{`${value}%`}</Text>} />
    </View>
  );
}
