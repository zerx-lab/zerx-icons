<script lang="ts">
  import { copy, trash } from "@zerx-ui/core/glyphs";
  import {
    DataTable,
    DataTableFilterChips,
    DataTableFilters,
    DataTablePagination,
    DataTableSelectionBar,
    DataTableTitle,
    rowActionsColumn,
    selectColumn,
    useDataTable,
    useUndoableRows,
    type DataTableColumn,
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import { members, roles, teams, type Member } from "./_data";

  const data = useUndoableRows(members, { getId: (row) => row.id });

  const columns: DataTableColumn<Member>[] = [
    selectColumn<Member>(),
    { id: "name", header: "Name", grow: true, hideable: false },
    { id: "role", header: "Role", type: "select", options: roles },
    { id: "team", header: "Team", type: "select", options: teams },
    { id: "joined", header: "Joined", type: "date" },
    rowActionsColumn<Member>((row) => [
      { label: "Copy email", icon: copyIcon, onSelect: () => void navigator.clipboard.writeText(row.email) },
      { label: "Remove", icon: trashIcon, destructive: true, onSelect: () => data.remove([row.id]) },
    ]),
  ];

  const table = useDataTable({
    get data() {
      return data.rows;
    },
    getRowId: (row) => row.id,
    defaultRowSelection: ["m2", "m3", "m5"],
    columns,
  });
</script>

{#snippet copyIcon()}<Icon glyph={copy} />{/snippet}
{#snippet trashIcon()}<Icon glyph={trash} />{/snippet}

<div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
  <div class="zx-data-table-toolbar">
    <DataTableTitle {table} as="h2">Team</DataTableTitle>
    <DataTableFilters {table} />
  </div>
  <DataTableFilterChips {table} />
  <DataTable {table} aria-label="Team members" onUndo={data.undo} onRedo={data.redo} />
  <DataTablePagination {table} />
  <DataTableSelectionBar
    {table}
    actions={(rows) => [
      {
        value: "copy",
        label: "Copy emails",
        icon: copyIcon,
        onSelect: () => void navigator.clipboard.writeText(rows.map((row) => row.email).join(", ")),
      },
      {
        value: "remove",
        label: "Remove from team",
        icon: trashIcon,
        destructive: true,
        onSelect: () => {
          data.remove(rows.map((row) => row.id));
          table.clearSelection();
        },
      },
    ]}
  />
</div>
