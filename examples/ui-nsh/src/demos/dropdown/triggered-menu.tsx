import { View } from "nsh";
import { Button, DropdownContent, DropdownMenu, DropdownSeparator, DropdownTrigger, MenuItem } from "zerx-ui-nsh";

export default function TriggeredMenu() {
  return (
    <View class="flex-1 items-center">
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Options</Button>
        </DropdownTrigger>
        <DropdownContent>
          <MenuItem value="edit" label="Edit" shortcut="mod+e" />
          <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
          <MenuItem value="archive" label="Archive" />
          <MenuItem value="move" label="Move" disabled />
          <DropdownSeparator />
          <MenuItem value="delete" label="Delete" destructive />
        </DropdownContent>
      </DropdownMenu>
    </View>
  );
}
