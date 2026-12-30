import { copy, trash } from "@zerx-ui/core/glyphs";
import {
  createDataTable,
  createUndoableRows,
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTablePagination,
  DataTableSelectionBar,
  DataTableTitle,
  rowActionsColumn,
  selectColumn,
  type DataTableColumn,
} from "@zerx-ui/solid";
import { members, roles, teams, type Member } from "./_data.ts";
import { Icon } from "./_icon.tsx";

const columns: DataTableColumn<Member>[] = [
  selectColumn<Member>(),
  { id: "name", header: "Name", grow: true, hideable: false },
  { id: "role", header: "Role", type: "select", options: roles },
  { id: "team", header: "Team", type: "select", options: teams },
  { id: "joined", header: "Joined", type: "date" },
];

export default function SelectionAndActions() {
  const data = createUndoableRows(members, { getId: (row) => row.id });
  const table = createDataTable({
    get data() {
      return data.rows;
    },
    getRowId: (row) => row.id,
    defaultRowSelection: ["m2", "m3", "m5"],
    columns: [
      ...columns,
      rowActionsColumn<Member>((row) => [
        { label: "Copy email", icon: <Icon glyph={copy} />, onSelect: () => void navigator.clipboard.writeText(row.email) },
        { label: "Remove", icon: <Icon glyph={trash} />, destructive: true, onSelect: () => data.remove([row.id]) },
      ]),
    ],
  });

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", "inline-size": "100%" }}>
      <div class="zx-data-table-toolbar">
        <DataTableTitle table={table} as="h2">
          Team
        </DataTableTitle>
        <DataTableFilters table={table} />
      </div>
      <DataTableFilterChips table={table} />
      <DataTable table={table} aria-label="Team members" onUndo={data.undo} onRedo={data.redo} />
      <DataTablePagination table={table} />
      <DataTableSelectionBar
        table={table}
        actions={(rows) => [
          {
            value: "copy",
            label: "Copy emails",
            icon: <Icon glyph={copy} />,
            onSelect: () => void navigator.clipboard.writeText(rows.map((row) => row.email).join(", ")),
          },
          {
            value: "remove",
            label: "Remove from team",
            icon: <Icon glyph={trash} />,
            destructive: true,
            onSelect: () => {
              data.remove(rows.map((row) => row.id));
              table.clearSelection();
            },
          },
        ]}
      />
    </div>
  );
}
