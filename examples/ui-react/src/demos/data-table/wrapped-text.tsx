import { DataTable, DataTableTitle, useDataTable, type DataTableColumn } from "@zerx-ui/react";
import { changelog, type Entry } from "./_data.ts";

const columns: DataTableColumn<Entry>[] = [
  { id: "version", header: "Version", width: 96 },
  { id: "date", header: "Released", type: "date", width: 128 },
  { id: "summary", header: "Summary", grow: true, minWidth: 240, lines: "wrap" },
];

export default function WrappedText() {
  const table = useDataTable({ data: changelog, columns, getRowId: (row) => row.id });

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, inlineSize: "100%" }}>
      <DataTableTitle table={table} as="h2">
        Changelog
      </DataTableTitle>
      <DataTable table={table} aria-label="Changelog" resizeColumns />
    </div>
  );
}
