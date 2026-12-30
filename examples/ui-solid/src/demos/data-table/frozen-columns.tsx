import { copy } from "@zerx-ui/core/glyphs";
import {
  createDataTable,
  DataTable,
  DataTableTitle,
  rowActionsColumn,
  selectColumn,
  type DataTableColumn,
} from "@zerx-ui/solid";
import { accounts, healthStates, plans, type Account } from "./_data.ts";
import { Icon } from "./_icon.tsx";

const columns: DataTableColumn<Account>[] = [
  selectColumn<Account>(),
  { id: "company", header: "Company", width: 176 },
  { id: "owner", header: "Owner", width: 160 },
  { id: "plan", header: "Plan", type: "select", options: plans, width: 128 },
  { id: "region", header: "Region", width: 152 },
  { id: "seats", header: "Seats", type: "number", align: "end", width: 96 },
  { id: "revenue", header: "Revenue", type: "number", align: "end", width: 128 },
  { id: "renewal", header: "Renewal", type: "date", width: 128 },
  { id: "health", header: "Health", type: "select", options: healthStates, width: 128 },
  rowActionsColumn<Account>((row) => [
    { label: "Copy name", icon: <Icon glyph={copy} />, onSelect: () => void navigator.clipboard.writeText(row.company) },
  ]),
];

export default function FrozenColumns() {
  const table = createDataTable({
    data: accounts,
    columns,
    getRowId: (row) => row.id,
    defaultPageSize: 6,
    pinning: true,
    defaultColumnPinning: { left: ["__select", "company"], right: ["__actions"] },
  });

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", "inline-size": "100%" }}>
      <DataTableTitle table={table} as="h2">
        Accounts
      </DataTableTitle>
      <DataTable table={table} aria-label="Accounts" />
    </div>
  );
}
