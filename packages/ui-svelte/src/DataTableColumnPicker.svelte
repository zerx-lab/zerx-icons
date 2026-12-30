<!-- 「可筛选列」菜单:Filter 按钮与 chip 行末尾的 + 共用。 -->
<script lang="ts" generics="Row">
  import { columnLabel } from "@zerx-ui/core/data-table";
  import { addableColumns } from "./data-table-helpers";
  import type { DataTableState } from "./data-table-state.svelte";
  import DropdownContent from "./DropdownContent.svelte";
  import DropdownEmpty from "./DropdownEmpty.svelte";
  import DropdownSearch from "./DropdownSearch.svelte";
  import MenuItem from "./MenuItem.svelte";

  let { table, align }: { table: DataTableState<Row>; align: "start" | "end" } = $props();

  let query = $state("");
  const columns = $derived(
    addableColumns(table).filter((column) => columnLabel(column).toLowerCase().includes(query.trim().toLowerCase())),
  );
</script>

<DropdownContent width={224} {align}>
  <DropdownSearch placeholder="Filter by…" bind:value={() => query, (next) => (query = next ?? "")} />
  {#each columns as column (column.id)}
    <MenuItem
      value={column.id}
      label={columnLabel(column)}
      icon={column.icon}
      onSelect={() => {
        table.addFilter(column.id);
        table.setPageIndex(0);
      }}
    />
  {/each}
  {#if columns.length === 0}<DropdownEmpty>No columns match</DropdownEmpty>{/if}
</DropdownContent>
