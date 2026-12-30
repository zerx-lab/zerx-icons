import { Text, View } from "nsh";
import {
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTablePagination,
  DataTableProvider,
  DataTableSearch,
  DataTableTitle,
  type DataTableColumn,
} from "zerx-ui-nsh";
import { invoices, invoiceStatuses, money } from "./_data";

const columns: DataTableColumn[] = [
  { id: "id", header: "Invoice", width: 104 },
  { id: "client", header: "Client", grow: true },
  { id: "status", header: "Status", type: "select", options: invoiceStatuses },
  { id: "amount", header: "Amount", type: "number", align: "end", cell: ({ value }) => <Text>{money(value)}</Text> },
  { id: "issued", header: "Issued", type: "date" },
];

export default function Filters() {
  return (
    <DataTableProvider
      data={invoices}
      columns={columns}
      defaultColumnFilters={[
        { id: "status", value: { kind: "options", values: ["Open", "Overdue", "Paid"] } },
        { id: "amount", value: { kind: "number", min: 900 } },
      ]}
    >
      <View class="flex-row flex-wrap items-center gap-1 mb-1">
        <View class="mr-auto">
          <DataTableTitle as="h2">Invoices</DataTableTitle>
        </View>
        <DataTableFilters />
        <DataTableSearch column="client" placeholder="Search clients…" />
      </View>
      <DataTableFilterChips />
      <DataTable ariaLabel="Invoices" />
      <DataTablePagination />
    </DataTableProvider>
  );
}
