import { View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function Steps() {
  return (
    <View class="gap-4" style={{ width: 288 }}>
      <Slider defaultValue={50} step={25} showSteps />
      <Slider defaultValue={50} step={10} showSteps />
    </View>
  );
}
