import { View } from "nsh";
import { NumberField } from "zerx-ui-nsh";

export default function Format() {
  return (
    <View class="w-44 gap-3">
      <NumberField defaultValue={24} min={0} format={{ style: "currency", currency: "USD" }} ariaLabel="Price" />
      <NumberField defaultValue={0.25} min={0} max={1} format={{ style: "percent" }} ariaLabel="Opacity" />
      <NumberField
        defaultValue={200}
        min={0}
        step={50}
        format={{ style: "unit", unit: "millisecond" }}
        ariaLabel="Duration"
      />
    </View>
  );
}
