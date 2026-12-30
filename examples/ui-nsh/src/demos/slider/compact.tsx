import { View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function Compact() {
  return (
    <View class="w-72 max-w-full">
      <Slider size="compact" defaultValue={25} />
    </View>
  );
}
