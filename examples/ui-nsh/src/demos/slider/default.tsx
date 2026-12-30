import { View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function Default() {
  return (
    <View class="w-72 max-w-full">
      <Slider size="default" label="Roundness" min={0} max={4} defaultValue={2} />
    </View>
  );
}
