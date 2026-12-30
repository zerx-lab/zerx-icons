<script setup lang="ts">
import {
  DataTable,
  DataTableTitle,
  moveRows,
  rowHandleColumn,
  selectColumn,
  useDataTable,
  useUndoableRows,
  type DataTableColumn,
  type DataTableRowMove,
} from "@zerx-ui/vue";
import { checklist, taskStatuses, type Step } from "./_data.ts";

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

function reorder(move: DataTableRowMove<unknown>): void {
  data.apply("Moved rows", (rows) => moveRows(rows, move as DataTableRowMove<Step>));
}
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <DataTableTitle :table="table" as="h2">Launch checklist</DataTableTitle>
    <DataTable :table="table" aria-label="Launch checklist" @row-reorder="reorder" @undo="data.undo()" @redo="data.redo()" />
  </div>
</template>
