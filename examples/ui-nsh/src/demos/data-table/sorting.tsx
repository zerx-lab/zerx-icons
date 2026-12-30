import { Text } from "nsh";
import { DataTable, DataTableProvider, type DataTableColumn } from "zerx-ui-nsh";
import { money, payments } from "./_data";

const columns: DataTableColumn[] = [
  { id: "payer", header: "Payer", grow: true },
  { id: "method", header: "Method" },
  {
    id: "amount",
    header: "Amount",
    type: "number",
    align: "end",
    cell: ({ value }) => <Text>{money(value)}</Text>,
  },
  { id: "date", header: "Date", type: "date" },
];

export default function Sorting() {
  return (
    <DataTableProvider data={payments} columns={columns} defaultSorting={[{ id: "amount", desc: true }]}>
      <DataTable ariaLabel="Payments" />
    </DataTableProvider>
  );
}
