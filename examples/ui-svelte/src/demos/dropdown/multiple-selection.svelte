<script lang="ts">
  import { Button, DropdownContent, DropdownMenu, DropdownTrigger, MenuItem } from "@zerx-ui/svelte";

  const columns = ["Name", "Status", "Owner", "Priority", "Updated"];
  let shown = $state(["Name", "Status"]);

  function toggle(column: string) {
    shown = shown.includes(column) ? shown.filter((other) => other !== column) : [...shown, column];
  }
</script>

<div style="display: flex; justify-content: center; align-items: flex-start; height: 308px">
  <DropdownMenu>
    <DropdownTrigger>
      {#snippet child(props)}
        <Button {...props} variant="secondary">Columns</Button>
      {/snippet}
    </DropdownTrigger>
    <DropdownContent multiple>
      {#each columns as column (column)}
        <MenuItem value={column} label={column} checked={shown.includes(column)} onSelect={() => toggle(column)} />
      {/each}
    </DropdownContent>
  </DropdownMenu>
</div>
