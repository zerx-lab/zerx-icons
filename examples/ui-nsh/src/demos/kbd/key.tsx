import { View } from "nsh";
import { Kbd } from "zerx-ui-nsh";

export default function Key() {
  return (
    <View class="flex-row gap-3">
      <Kbd>Esc</Kbd>
      <Kbd>↵</Kbd>
      <Kbd>Tab</Kbd>
    </View>
  );
}
