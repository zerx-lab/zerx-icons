import { Clipboard, View } from "nsh";
import { DataTable, DataTableProvider, DataTableTitle, type DataTableColumn } from "zerx-ui-nsh";
import { accounts, healthStates, plans } from "./_data";

const columns: DataTableColumn[] = [
  { id: "__select", helper: "select" },
  { id: "company", header: "Company", width: 176 },
  { id: "owner", header: "Owner", width: 160 },
  { id: "plan", header: "Plan", type: "select", options: plans, width: 128 },
  { id: "region", header: "Region", width: 152 },
  { id: "seats", header: "Seats", type: "number", align: "end", width: 96 },
  { id: "revenue", header: "Revenue", type: "number", align: "end", width: 128 },
  { id: "renewal", header: "Renewal", type: "date", width: 128 },
  { id: "health", header: "Health", type: "select", options: healthStates, width: 128 },
  { id: "__actions", helper: "actions", actions: [{ value: "copy", label: "Copy name", icon: "copy" }] },
];

export default function FrozenColumns() {
  return (
    <View class="w-full gap-2">
      <DataTableProvider
        data={accounts}
        columns={columns}
        defaultPageSize={6}
        defaultColumnPinning={{ left: ["__select", "company"], right: ["__actions"] }}
      >
        <DataTableTitle as="h2">Accounts</DataTableTitle>
        <DataTable
          ariaLabel="Accounts"
          onRowAction={({ call }) => void Clipboard.writeText((call.row as { company: string }).company)}
        />
      </DataTableProvider>
    </View>
  );
}
