import { View } from "nsh";
import { DataTable, DataTableProvider, DataTableTitle, type DataTableColumn } from "zerx-ui-nsh";
import { taskStatuses, taskTags, tasks } from "./_data";

const columns: DataTableColumn[] = [
  { id: "title", header: "Title", grow: true, minWidth: 200, editable: true },
  { id: "status", header: "Status", type: "select", options: taskStatuses, editable: true },
  { id: "points", header: "Points", type: "number", align: "end", width: 80, editable: true },
  { id: "due", header: "Due", type: "date", editable: true },
  { id: "tags", header: "Tags", type: "tags", options: taskTags, creatable: true, editable: true },
  { id: "link", header: "Link", type: "link", editable: true },
];

export default function EditableCells() {
  return (
    <View class="w-full gap-2">
      <DataTableProvider data={tasks} columns={columns}>
        <DataTableTitle as="h2">Tasks</DataTableTitle>
        <DataTable ariaLabel="Tasks" />
      </DataTableProvider>
    </View>
  );
}
