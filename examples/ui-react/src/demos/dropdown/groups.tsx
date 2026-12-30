import { Dropdown, DropdownLabel, DropdownSeparator, MenuItem } from "@zerx-ui/react";
import { useState } from "react";

const sorts = ["Name", "Date modified", "Size"];

export default function Groups() {
  const [sort, setSort] = useState("Name");

  return (
    <Dropdown aria-label="File options">
      <DropdownLabel>Sort by</DropdownLabel>
      {sorts.map((label) => (
        <MenuItem key={label} value={label} label={label} checked={sort === label} onSelect={() => setSort(label)} />
      ))}
      <DropdownSeparator />
      <DropdownLabel>Actions</DropdownLabel>
      <MenuItem value="rename" label="Rename" />
      <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
      <MenuItem value="delete" label="Delete" destructive />
    </Dropdown>
  );
}
