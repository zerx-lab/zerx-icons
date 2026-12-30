<script lang="ts">
  import {
    DataTable,
    DataTableTitle,
    moveRows,
    rowHandleColumn,
    selectColumn,
    useDataTable,
    useUndoableRows,
    type DataTableColumn,
  } from "@zerx-ui/svelte";
  import { checklist, taskStatuses, type Step } from "./_data";

  const columns: DataTableColumn<Step>[] = [
    rowHandleColumn<Step>(),
    selectColumn<Step>(),
    { id: "step", header: "Step", grow: true, sortable: false },
    { id: "owner", header: "Owner", sortable: false },
    { id: "status", header: "Status", type: "select", options: taskStatuses, sortable: false },
  ];

  const data = useUndoableRows(checklist, { getId: (row) => row.id });
  const table = useDataTable({
    get data() {
      return data.rows;
    },
    columns,
    getRowId: (row) => row.id,
    defaultRowSelection: ["s4", "s5"],
  });
</script>

<div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
  <DataTableTitle {table} as="h2">Launch checklist</DataTableTitle>
  <DataTable
    {table}
    aria-label="Launch checklist"
    onRowReorder={(move) => data.apply("Moved rows", (rows) => moveRows(rows, move))}
    onUndo={data.undo}
    onRedo={data.redo}
  />
</div>
