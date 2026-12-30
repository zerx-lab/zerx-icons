import {
  createDataTable,
  DataTable,
  DataTableSearch,
  DataTableTitle,
  selectColumn,
  type DataTableColumn,
} from "@zerx-ui/solid";
import { files, type Node } from "./_data.ts";

const size = (kilobytes: number) =>
  kilobytes < 1000 ? `${kilobytes} KB` : `${(kilobytes / 1000).toFixed(1)} MB`;

const columns: DataTableColumn<Node>[] = [
  selectColumn<Node>(),
  { id: "name", header: "Name", grow: true },
  { id: "kind", header: "Kind" },
  { id: "size", header: "Size", type: "number", align: "end", cell: (row) => size(row.size) },
  { id: "modified", header: "Modified", type: "date" },
];

export default function SubRows() {
  const table = createDataTable({
    data: files,
    columns,
    getRowId: (row) => row.id,
    getSubRows: (row) => row.children,
    defaultExpanded: ["design"],
  });

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", "inline-size": "100%" }}>
      <div class="zx-data-table-toolbar">
        <DataTableTitle table={table} as="h2">
          Files
        </DataTableTitle>
        <DataTableSearch table={table} column="name" placeholder="Search files…" />
      </div>
      <DataTable table={table} aria-label="Files" />
    </div>
  );
}
