import { Text, View } from "nsh";
import { Slider } from "zerx-ui-nsh";

export default function NonUniformSteps() {
  return (
    <View class="w-72 max-w-full">
      <Slider
        label="Rating"
        steps={[0.1, 0.5, 0.7, 1.1, 1.3]}
        defaultValue={0.7}
        showSteps
        formatValue={(value) => <Text>{`${value} A`}</Text>}
      />
    </View>
  );
}
