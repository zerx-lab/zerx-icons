import { createDataTable, DataTable, type DataTableColumn } from "@zerx-ui/solid";
import { payments, type Payment } from "./_data.ts";

const columns: DataTableColumn<Payment>[] = [
  { id: "payer", header: "Payer", grow: true },
  { id: "method", header: "Method" },
  {
    id: "amount",
    header: "Amount",
    type: "number",
    align: "end",
    cell: (row) => `$${row.amount.toLocaleString("en-US")}`,
  },
  { id: "date", header: "Date", type: "date" },
];

export default function Sorting() {
  const table = createDataTable({
    data: payments,
    columns,
    getRowId: (row) => row.id,
    defaultSorting: [{ id: "amount", desc: true }],
  });

  return <DataTable table={table} aria-label="Payments" />;
}
