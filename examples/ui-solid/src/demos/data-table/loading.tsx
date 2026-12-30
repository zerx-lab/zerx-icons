import { Button, createDataTable, DataTable, type DataTableColumn } from "@zerx-ui/solid";
import { createSignal } from "solid-js";
import { payments, type Payment } from "./_data.ts";

const columns: DataTableColumn<Payment>[] = [
  { id: "payer", header: "Payer", grow: true },
  { id: "method", header: "Method" },
  { id: "amount", header: "Amount", type: "number", align: "end" },
  { id: "date", header: "Date", type: "date" },
];

export default function Loading() {
  const [loading, setLoading] = createSignal(true);
  const table = createDataTable({
    get data() {
      return loading() ? [] : payments;
    },
    columns,
    getRowId: (row) => row.id,
    defaultPageSize: 5,
  });

  return (
    <div
      style={{
        display: "flex",
        "flex-direction": "column",
        "align-items": "flex-start",
        gap: "8px",
        "inline-size": "100%",
      }}
    >
      <Button variant="secondary" onClick={() => setLoading(!loading())}>
        {loading() ? "Load rows" : "Start loading again"}
      </Button>
      <DataTable
        table={table}
        aria-label="Payments"
        loading={loading()}
        loadingRows={5}
        style={{ "align-self": "stretch" }}
      />
    </div>
  );
}
