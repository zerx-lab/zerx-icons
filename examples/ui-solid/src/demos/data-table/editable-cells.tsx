import { createDataTable, createUndoableRows, DataTable, DataTableTitle, type DataTableColumn } from "@zerx-ui/solid";
import { tasks, taskStatuses, taskTags, type Task } from "./_data.ts";

const columns: DataTableColumn<Task>[] = [
  { id: "title", header: "Title", grow: true, minWidth: 200, editable: true },
  { id: "status", header: "Status", type: "select", options: taskStatuses, editable: true },
  { id: "points", header: "Points", type: "number", align: "end", width: 80, editable: true },
  { id: "due", header: "Due", type: "date", editable: true },
  { id: "tags", header: "Tags", type: "tags", options: taskTags, creatable: true, editable: true },
  { id: "link", header: "Link", type: "link", editable: true },
];

export default function EditableCells() {
  const data = createUndoableRows(tasks, { getId: (row) => row.id });
  const table = createDataTable({
    get data() {
      return data.rows;
    },
    columns,
    getRowId: (row) => row.id,
  });

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", "inline-size": "100%" }}>
      <DataTableTitle table={table} as="h2">
        Tasks
      </DataTableTitle>
      <DataTable
        table={table}
        aria-label="Tasks"
        onCellEdit={({ rowId, columnId, value }) => data.edit(rowId, { [columnId]: value })}
        onUndo={data.undo}
        onRedo={data.redo}
      />
    </div>
  );
}
