import { createDataTable, DataTable, DataTableSearch, DataTableTitle, type DataTableColumn } from "@zerx-ui/solid";
import { members, roles, type Member } from "./_data.ts";

const columns: DataTableColumn<Member>[] = [
  { id: "name", header: "Name", grow: true },
  { id: "email", header: "Email" },
  { id: "role", header: "Role", type: "select", options: roles },
  { id: "team", header: "Team" },
];

export default function SearchAndEmpty() {
  const table = createDataTable({ data: members, columns, getRowId: (row) => row.id, defaultPageSize: 6 });

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", "inline-size": "100%" }}>
      <div class="zx-data-table-toolbar">
        <DataTableTitle table={table} as="h2">
          People
        </DataTableTitle>
        <DataTableSearch table={table} collapsible={false} placeholder="Search everything…" />
      </div>
      <DataTable
        table={table}
        aria-label="People"
        empty={{
          title: "No one matches",
          description: "Try a name, an email or a team.",
          action: { label: "Clear search", onSelect: () => table.setSearch("") },
        }}
      />
    </div>
  );
}
