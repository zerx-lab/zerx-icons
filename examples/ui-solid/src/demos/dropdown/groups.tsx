import { Dropdown, DropdownLabel, DropdownSeparator, MenuItem } from "@zerx-ui/solid";
import { createSignal, For } from "solid-js";

const sorts = ["Name", "Date modified", "Size"];

export default function Groups() {
  const [sort, setSort] = createSignal("Name");

  return (
    <Dropdown aria-label="File options">
      <DropdownLabel>Sort by</DropdownLabel>
      <For each={sorts}>
        {(label) => <MenuItem value={label} label={label} checked={sort() === label} onSelect={() => setSort(label)} />}
      </For>
      <DropdownSeparator />
      <DropdownLabel>Actions</DropdownLabel>
      <MenuItem value="rename" label="Rename" />
      <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
      <MenuItem value="delete" label="Delete" destructive />
    </Dropdown>
  );
}
