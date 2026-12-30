import { Clipboard, signal, View } from "nsh";
import {
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTablePagination,
  DataTableProvider,
  DataTableSelectionBar,
  DataTableTitle,
  type DataTableColumn,
} from "zerx-ui-nsh";
import { members, roles, teams, type Member } from "./_data";

const columns: DataTableColumn[] = [
  { id: "select", helper: "select" },
  { id: "name", header: "Name", grow: true, hideable: false },
  { id: "role", header: "Role", type: "select", options: roles },
  { id: "team", header: "Team", type: "select", options: teams },
  { id: "joined", header: "Joined", type: "date" },
  {
    id: "actions",
    helper: "actions",
    actions: [
      { value: "copy", label: "Copy email", icon: "copy" },
      { value: "remove", label: "Remove", icon: "trash", destructive: true },
    ],
  },
];

export default function SelectionAndActions() {
  const rows = signal(members);
  const selected = signal(["m2", "m3", "m5"]);
  return (
    <DataTableProvider
      data={rows()}
      columns={columns}
      onDataChange={({ rows: next }) => rows.set(next as Member[])}
      rowSelection={selected()}
      onRowSelectionChange={({ ids }) => selected.set(ids)}
    >
      <View class="flex-row flex-wrap items-center gap-1 mb-1">
        <View class="mr-auto">
          <DataTableTitle as="h2">Team</DataTableTitle>
        </View>
        <DataTableFilters />
      </View>
      <DataTableFilterChips />
      <DataTable
        ariaLabel="Team members"
        onRowAction={({ call }) => {
          if (call.value === "copy") void Clipboard.writeText((call.row as Member).email);
          else rows.set(rows().filter((row) => row.id !== call.rowId));
        }}
      />
      <DataTablePagination />
      <DataTableSelectionBar
        actions={[
          { value: "copy", label: "Copy emails", icon: "copy" },
          { value: "remove", label: "Remove from team", icon: "trash", destructive: true },
        ]}
        onAction={({ call }) => {
          if (call.value === "copy") {
            void Clipboard.writeText((call.rows as Member[]).map((row) => row.email).join(", "));
          } else {
            rows.set(rows().filter((row) => !call.rowIds.includes(row.id)));
            selected.set([]);
          }
        }}
      />
    </DataTableProvider>
  );
}
