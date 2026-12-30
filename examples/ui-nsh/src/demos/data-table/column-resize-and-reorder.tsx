import { View } from "nsh";
import {
  DataTable,
  DataTableProvider,
  DataTableTitle,
  DataTableViewOptions,
  type DataTableColumn,
} from "zerx-ui-nsh";
import { accounts, plans } from "./_data";

const columns: DataTableColumn[] = [
  { id: "company", header: "Company", width: 176 },
  { id: "owner", header: "Owner", width: 144 },
  { id: "plan", header: "Plan", type: "select", options: plans, width: 112 },
  { id: "region", header: "Region", width: 136 },
  { id: "seats", header: "Seats", type: "number", align: "end", width: 88 },
];

export default function ColumnResizeAndReorder() {
  return (
    <View class="w-full gap-2">
      <DataTableProvider
        data={accounts}
        columns={columns}
        defaultPageSize={6}
        // 打开时 Plan 已经挪到第二列。
        defaultColumnOrder={["company", "plan", "owner", "region", "seats"]}
      >
        <View class="mb-1 flex-row flex-wrap items-center gap-1">
          <View class="mr-auto">
            <DataTableTitle as="h2">Accounts</DataTableTitle>
          </View>
          <DataTableViewOptions />
        </View>
        <DataTable ariaLabel="Accounts" resizeColumns reorderColumns />
      </DataTableProvider>
    </View>
  );
}
