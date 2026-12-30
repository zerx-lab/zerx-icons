import { signal } from "nsh";
import { Dropdown, DropdownLabel, DropdownSeparator, MenuItem } from "zerx-ui-nsh";

const sorts = ["Name", "Date modified", "Size"];

export default function Groups() {
  const sort = signal("Name");

  return (
    <Dropdown label="File options">
      <DropdownLabel>Sort by</DropdownLabel>
      {sorts.map((label) => (
        <MenuItem value={label} label={label} checked={sort() === label} onSelect={() => sort.set(label)} />
      ))}
      <DropdownSeparator />
      <DropdownLabel>Actions</DropdownLabel>
      <MenuItem value="rename" label="Rename" />
      <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
      <MenuItem value="delete" label="Delete" destructive />
    </Dropdown>
  );
}
