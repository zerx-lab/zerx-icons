<script lang="ts">
  import {
    DataTable,
    DataTableSearch,
    DataTableTitle,
    selectColumn,
    useDataTable,
    type DataTableColumn,
  } from "@zerx-ui/svelte";
  import { files, type Node } from "./_data";

  const size = (kilobytes: number) =>
    kilobytes < 1000 ? `${kilobytes} KB` : `${(kilobytes / 1000).toFixed(1)} MB`;

  const columns: DataTableColumn<Node>[] = [
    selectColumn<Node>(),
    { id: "name", header: "Name", grow: true },
    { id: "kind", header: "Kind" },
    { id: "size", header: "Size", type: "number", align: "end", cell: sizeCell },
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

{#snippet sizeCell(row: Node)}{size(row.size)}{/snippet}

<div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
  <div class="zx-data-table-toolbar">
    <DataTableTitle {table} as="h2">Files</DataTableTitle>
    <DataTableSearch {table} column="name" placeholder="Search files…" />
  </div>
  <DataTable {table} aria-label="Files" />
</div>
