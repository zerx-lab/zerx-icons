import {
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTablePagination,
  DataTableSearch,
  DataTableTitle,
  useDataTable,
  type DataTableColumn,
} from "@zerx-ui/react";
import { invoices, invoiceStatuses, type Invoice } from "./_data.ts";

const columns: DataTableColumn<Invoice>[] = [
  { id: "id", header: "Invoice", width: 104 },
  { id: "client", header: "Client", grow: true },
  { id: "status", header: "Status", type: "select", options: invoiceStatuses },
  {
    id: "amount",
    header: "Amount",
    type: "number",
    align: "end",
    cell: (row) => `$${row.amount.toLocaleString("en-US")}`,
  },
  { id: "issued", header: "Issued", type: "date" },
];

export default function Filters() {
  const table = useDataTable({
    data: invoices,
    columns,
    getRowId: (row) => row.id,
    defaultColumnFilters: [
      { id: "status", value: { kind: "options", values: ["Open", "Overdue", "Paid"] } },
      { id: "amount", value: { kind: "number", min: 900 } },
    ],
  });

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, inlineSize: "100%" }}>
      <div className="zx-data-table-toolbar">
        <DataTableTitle table={table} as="h2">
          Invoices
        </DataTableTitle>
        <DataTableFilters table={table} />
        <DataTableSearch table={table} column="client" placeholder="Search clients…" />
      </div>
      <DataTableFilterChips table={table} />
      <DataTable table={table} aria-label="Invoices" />
      <DataTablePagination table={table} />
    </div>
  );
}
