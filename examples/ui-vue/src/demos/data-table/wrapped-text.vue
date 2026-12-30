<script setup lang="ts">
import { DataTable, DataTableTitle, useDataTable, type DataTableColumn } from "@zerx-ui/vue";
import { changelog, type Entry } from "./_data.ts";

const columns: DataTableColumn<Entry>[] = [
  { id: "version", header: "Version", width: 96 },
  { id: "date", header: "Released", type: "date", width: 128 },
  { id: "summary", header: "Summary", grow: true, minWidth: 240, lines: "wrap" },
];

const table = useDataTable({ data: changelog, columns, getRowId: (row) => row.id });
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <DataTableTitle :table="table" as="h2">Changelog</DataTableTitle>
    <DataTable :table="table" aria-label="Changelog" resize-columns />
  </div>
</template>
