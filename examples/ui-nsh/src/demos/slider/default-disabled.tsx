import { View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function DefaultDisabled() {
  return (
    <View class="w-72 max-w-full">
      <Slider size="default" label="Roundness" min={0} max={4} value={2} disabled />
    </View>
  );
}
