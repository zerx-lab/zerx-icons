import { View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function ValueDisplay() {
  return (
    <View class="gap-6" style={{ width: 288 }}>
      <Slider label="Volume" valuePosition="left" defaultValue={40} />
      <Slider label="Volume" valuePosition="right" defaultValue={60} />
      <Slider valuePosition="tooltip" defaultValue={50} />
    </View>
  );
}
