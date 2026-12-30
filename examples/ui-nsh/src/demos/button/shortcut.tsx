import { View } from "nsh";
import { Button } from "zerx-ui-nsh";

export default function Shortcut() {
  return (
    <View class="flex-row flex-wrap gap-2">
      <Button shortcut="⌘↵">Insert</Button>
      <Button variant="secondary" shortcut="⌘K">
        Find
      </Button>
      <Button variant="tertiary" shortcut={["Ctrl", "S"]}>
        Save
      </Button>
    </View>
  );
}
