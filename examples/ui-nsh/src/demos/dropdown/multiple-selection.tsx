import { signal, View } from "nsh";
import { Button, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem } from "zerx-ui-nsh";

const columns = ["Name", "Status", "Owner", "Priority", "Updated"];

export default function MultipleSelection() {
  const shown = signal(["Name", "Status"]);
  return (
    <View class="flex-1 items-center">
      <DropdownMenu>
        <DropdownTrigger>
          <Button variant="secondary">Columns</Button>
        </DropdownTrigger>
        <DropdownContent multiple>
          {columns.map((column) => (
            <MenuItem
              value={column}
              label={column}
              checked={shown().includes(column)}
              onSelect={() =>
                shown.update((list) => (list.includes(column) ? list.filter((other) => other !== column) : [...list, column]))
              }
            />
          ))}
        </DropdownContent>
      </DropdownMenu>
    </View>
  );
}
