import {
  DataTable,
  DataTableTitle,
  moveRows,
  rowHandleColumn,
  selectColumn,
  useDataTable,
  useUndoableRows,
  type DataTableColumn,
} from "@zerx-ui/react";
import { checklist, taskStatuses, type Step } from "./_data.ts";

const columns: DataTableColumn<Step>[] = [
  rowHandleColumn<Step>(),
  selectColumn<Step>(),
  { id: "step", header: "Step", grow: true, sortable: false },
  { id: "owner", header: "Owner", sortable: false },
  { id: "status", header: "Status", type: "select", options: taskStatuses, sortable: false },
];

export default function RowReorder() {
  const data = useUndoableRows(checklist, { getId: (row) => row.id });
  const table = useDataTable({
    data: data.rows,
    columns,
    getRowId: (row) => row.id,
    defaultRowSelection: ["s4", "s5"],
  });

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, inlineSize: "100%" }}>
      <DataTableTitle table={table} as="h2">
        Launch checklist
      </DataTableTitle>
      <DataTable
        table={table}
        aria-label="Launch checklist"
        onRowReorder={(move) => data.apply("Moved rows", (rows) => moveRows(rows, move))}
        onUndo={data.undo}
        onRedo={data.redo}
      />
    </div>
  );
}
