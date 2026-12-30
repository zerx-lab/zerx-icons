import { Text, View } from "nsh";
import {
  DataTable,
  DataTableProvider,
  DataTableSearch,
  DataTableTitle,
  type DataTableColumn,
} from "zerx-ui-nsh";
import { files } from "./_data";

const size = (kilobytes: number) =>
  kilobytes < 1000 ? `${kilobytes} KB` : `${(kilobytes / 1000).toFixed(1)} MB`;

const columns: DataTableColumn[] = [
  { id: "__select", helper: "select" },
  { id: "name", header: "Name", grow: true },
  { id: "kind", header: "Kind" },
  {
    id: "size",
    header: "Size",
    type: "number",
    align: "end",
    cell: ({ value }) => <Text>{size(value as number)}</Text>,
  },
  { id: "modified", header: "Modified", type: "date" },
];

export default function SubRows() {
  return (
    <View class="w-full gap-2">
      <DataTableProvider data={files} columns={columns} subRows="children" defaultExpanded={["design"]}>
        <View class="mb-1 flex-row flex-wrap items-center gap-1">
          <View class="mr-auto">
            <DataTableTitle as="h2">Files</DataTableTitle>
          </View>
          <DataTableSearch column="name" placeholder="Search files…" />
        </View>
        <DataTable ariaLabel="Files" />
      </DataTableProvider>
    </View>
  );
}
