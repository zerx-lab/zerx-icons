<script setup lang="ts">
import { DataTable, DataTableSearch, DataTableTitle, selectColumn, useDataTable, type DataTableColumn } from "@zerx-ui/vue";
import { files, type Node } from "./_data.ts";

const size = (kilobytes: number) => (kilobytes < 1000 ? `${kilobytes} KB` : `${(kilobytes / 1000).toFixed(1)} MB`);

const columns: DataTableColumn<Node>[] = [
  selectColumn<Node>(),
  { id: "name", header: "Name", grow: true },
  { id: "kind", header: "Kind" },
  { id: "size", header: "Size", type: "number", align: "end" },
  { id: "modified", header: "Modified", type: "date" },
];

const table = useDataTable({
  data: files,
  columns,
  getRowId: (row) => row.id,
  getSubRows: (row) => row.children,
  defaultExpanded: ["design"],
});
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <div class="zx-data-table-toolbar">
      <DataTableTitle :table="table" as="h2">Files</DataTableTitle>
      <DataTableSearch :table="table" column="name" placeholder="Search files…" />
    </div>
    <DataTable :table="table" aria-label="Files">
      <template #cell-size="{ row }">{{ size((row as Node).size) }}</template>
    </DataTable>
  </div>
</template>
