import { signal, View } from "nsh";
import { Button, DataTable, DataTableProvider, type DataTableColumn } from "zerx-ui-nsh";
import { payments } from "./_data";

const columns: DataTableColumn[] = [
  { id: "payer", header: "Payer", grow: true },
  { id: "method", header: "Method" },
  { id: "amount", header: "Amount", type: "number", align: "end" },
  { id: "date", header: "Date", type: "date" },
];

export default function Loading() {
  const loading = signal(true);
  return (
    <View class="w-full items-start gap-2">
      <Button variant="secondary" onClick={() => loading.set(!loading())}>
        {loading() ? "Load rows" : "Start loading again"}
      </Button>
      <View class="self-stretch">
        <DataTableProvider data={loading() ? [] : payments} columns={columns} defaultPageSize={5}>
          <DataTable ariaLabel="Payments" loading={loading()} loadingRows={5} />
        </DataTableProvider>
      </View>
    </View>
  );
}
