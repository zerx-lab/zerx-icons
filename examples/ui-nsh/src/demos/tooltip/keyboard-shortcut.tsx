import { View } from "nsh";
import { Button, Tooltip } from "zerx-ui-nsh";

export default function KeyboardShortcut() {
  return (
    <View class="flex-row gap-2">
      <Tooltip content="Search" shortcut="mod+k">
        <Button variant="secondary">Search</Button>
      </Tooltip>
      <Tooltip content="Open file" shortcut="⇧⌘O">
        <Button variant="secondary">Open</Button>
      </Tooltip>
    </View>
  );
}
