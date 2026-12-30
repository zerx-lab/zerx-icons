<script lang="ts">
  import { DataTable, DataTableTitle, useDataTable, type DataTableColumn } from "@zerx-ui/svelte";
  import { changelog, type Entry } from "./_data";

  const columns: DataTableColumn<Entry>[] = [
    { id: "version", header: "Version", width: 96 },
    { id: "date", header: "Released", type: "date", width: 128 },
    { id: "summary", header: "Summary", grow: true, minWidth: 240, lines: "wrap" },
  ];

  const table = useDataTable({ data: changelog, columns, getRowId: (row) => row.id });
</script>

<div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
  <DataTableTitle {table} as="h2">Changelog</DataTableTitle>
  <DataTable {table} aria-label="Changelog" resizeColumns />
</div>
