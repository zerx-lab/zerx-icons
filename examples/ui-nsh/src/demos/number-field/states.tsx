import { View } from "nsh";
import { NumberField } from "zerx-ui-nsh";

export default function States() {
  return (
    <View class="w-44 gap-3">
      <NumberField defaultValue={4} disabled ariaLabel="Columns" />
      <NumberField defaultValue={2} steppers={false} ariaLabel="Rows" />
    </View>
  );
}
