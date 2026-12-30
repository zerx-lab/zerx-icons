<script setup lang="ts">
import { DataTable, DataTableTitle, useDataTable, useUndoableRows, type DataTableColumn } from "@zerx-ui/vue";
import { tasks, taskStatuses, taskTags, type Task } from "./_data.ts";

const columns: DataTableColumn<Task>[] = [
  { id: "title", header: "Title", grow: true, minWidth: 200, editable: true },
  { id: "status", header: "Status", type: "select", options: taskStatuses, editable: true },
  { id: "points", header: "Points", type: "number", align: "end", width: 80, editable: true },
  { id: "due", header: "Due", type: "date", editable: true },
  { id: "tags", header: "Tags", type: "tags", options: taskTags, creatable: true, editable: true },
  { id: "link", header: "Link", type: "link", editable: true },
];

const data = useUndoableRows(tasks, { getId: (row) => row.id });
const table = useDataTable({
  get data() {
    return data.rows;
  },
  columns,
  getRowId: (row) => row.id,
});

function edit({ rowId, columnId, value }: { rowId: string; columnId: string; value: unknown }): void {
  data.edit(rowId, { [columnId]: value });
}
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <DataTableTitle :table="table" as="h2">Tasks</DataTableTitle>
    <DataTable :table="table" aria-label="Tasks" @cell-edit="edit" @undo="data.undo()" @redo="data.redo()" />
  </div>
</template>
