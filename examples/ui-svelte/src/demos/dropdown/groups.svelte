<script lang="ts">
  import { Dropdown, DropdownLabel, DropdownSeparator, MenuItem } from "@zerx-ui/svelte";

  const sorts = ["Name", "Date modified", "Size"];
  let sort = $state("Name");
</script>

<Dropdown aria-label="File options">
  <DropdownLabel>Sort by</DropdownLabel>
  {#each sorts as label (label)}
    <MenuItem value={label} {label} checked={sort === label} onSelect={() => (sort = label)} />
  {/each}
  <DropdownSeparator />
  <DropdownLabel>Actions</DropdownLabel>
  <MenuItem value="rename" label="Rename" />
  <MenuItem value="duplicate" label="Duplicate" shortcut="mod+d" />
  <MenuItem value="delete" label="Delete" destructive />
</Dropdown>
