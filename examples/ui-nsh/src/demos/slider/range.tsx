import { View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function Range() {
  return (
    <View class="w-72 max-w-full">
      <Slider defaultValue={[25, 75]} />
    </View>
  );
}
