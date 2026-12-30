import { View } from "nsh";
import { KbdGroup } from "zerx-ui-nsh";

export default function Combo() {
  return (
    <View class="flex-row flex-wrap gap-4">
      <KbdGroup keys="mod+k" />
      <KbdGroup keys="mod+shift+p" />
      <KbdGroup keys="alt+↑" />
      <KbdGroup keys={["Page Up"]} />
    </View>
  );
}
