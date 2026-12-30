import { View } from "nsh";
import { DataTable, DataTableProvider, DataTableTitle, type DataTableColumn } from "zerx-ui-nsh";
import { checklist, taskStatuses } from "./_data";

const columns: DataTableColumn[] = [
  { id: "__handle", helper: "handle" },
  { id: "__select", helper: "select" },
  { id: "step", header: "Step", grow: true, sortable: false },
  { id: "owner", header: "Owner", sortable: false },
  { id: "status", header: "Status", type: "select", options: taskStatuses, sortable: false },
];

export default function RowReorder() {
  return (
    <View class="w-full gap-2">
      <DataTableProvider data={checklist} columns={columns} defaultRowSelection={["s4", "s5"]}>
        <DataTableTitle as="h2">Launch checklist</DataTableTitle>
        <DataTable ariaLabel="Launch checklist" />
      </DataTableProvider>
    </View>
  );
}
