import { Text, View } from "nsh";
import { NumberField, NumberFieldGroup, NumberFieldScrubArea } from "zerx-ui-nsh";

export default function ScrubLabel() {
  return (
    <View class="items-center gap-4">
      <Text class="max-w-80 text-center text-[13px] text-muted-foreground">
        Drag the label sideways to change the value, one step every 4px. Hold Shift for steps of ten, Alt for tenths.
      </Text>
      <View class="w-44">
        <NumberField
          defaultValue={200}
          min={0}
          max={1000}
          step={10}
          format={{ style: "unit", unit: "millisecond" }}
        >
          <NumberFieldScrubArea>Duration</NumberFieldScrubArea>
          <NumberFieldGroup />
        </NumberField>
      </View>
    </View>
  );
}
