import { View } from "nsh";
import {
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTableProvider,
  DataTableSaveView,
  DataTableTitle,
  DataTableViewOptions,
  DataTableViews,
  type DataTableColumn,
  type View as SavedView,
} from "zerx-ui-nsh";
import { invoices, invoiceStatuses, money } from "./_data";

const columns: DataTableColumn[] = [
  { id: "id", header: "Invoice", width: 104 },
  { id: "client", header: "Client", grow: true },
  { id: "status", header: "Status", type: "select", options: invoiceStatuses },
  { id: "amount", header: "Amount", type: "number", align: "end" },
  { id: "issued", header: "Issued", type: "date" },
];

const views: SavedView[] = [
  {
    id: "overdue",
    name: "Overdue",
    state: {
      columnFilters: [{ id: "status", value: { kind: "options", values: ["Overdue"] } }],
      search: "",
      sorting: [],
      columnVisibility: {},
    },
  },
  {
    id: "large",
    name: "Over $3,000",
    state: {
      columnFilters: [{ id: "amount", value: { kind: "number", min: 3000 } }],
      search: "",
      sorting: [{ id: "amount", desc: true }],
      columnVisibility: { issued: false },
    },
  },
];

export default function SavedViews() {
  return (
    <DataTableProvider data={invoices} columns={columns} defaultPageSize={6} defaultViews={views}>
      <View class="flex-row flex-wrap items-center gap-1 mb-1">
        <View class="mr-auto">
          <DataTableTitle as="h2">Invoices</DataTableTitle>
        </View>
        <DataTableFilters />
        <DataTableViewOptions />
      </View>
      <DataTableViews />
      <DataTableFilterChips>
        <DataTableSaveView />
      </DataTableFilterChips>
      <DataTable ariaLabel="Invoices" />
    </DataTableProvider>
  );
}
