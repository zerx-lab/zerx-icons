import { View } from "nsh";
import { DataTable, DataTableProvider, DataTableTitle, type DataTableColumn } from "zerx-ui-nsh";
import { changelog } from "./_data";

const columns: DataTableColumn[] = [
  { id: "version", header: "Version", width: 96 },
  { id: "date", header: "Released", type: "date", width: 128 },
  { id: "summary", header: "Summary", grow: true, minWidth: 240, lines: "wrap" },
];

export default function WrappedText() {
  return (
    <View class="w-full gap-2">
      <DataTableProvider data={changelog} columns={columns}>
        <DataTableTitle as="h2">Changelog</DataTableTitle>
        <DataTable ariaLabel="Changelog" resizeColumns />
      </DataTableProvider>
    </View>
  );
}
