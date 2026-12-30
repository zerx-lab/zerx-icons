import { View } from "nsh";
import { NumberField } from "zerx-ui-nsh";

export default function Basic() {
  return (
    <View class="w-44">
      <NumberField defaultValue={3} min={1} ariaLabel="Seats" />
    </View>
  );
}
