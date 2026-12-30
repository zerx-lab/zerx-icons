import { Button, DataTable, useDataTable, type DataTableColumn } from "@zerx-ui/react";
import { useState } from "react";
import { payments, type Payment } from "./_data.ts";

const columns: DataTableColumn<Payment>[] = [
  { id: "payer", header: "Payer", grow: true },
  { id: "method", header: "Method" },
  { id: "amount", header: "Amount", type: "number", align: "end" },
  { id: "date", header: "Date", type: "date" },
];

export default function Loading() {
  const [loading, setLoading] = useState(true);
  const table = useDataTable({
    data: loading ? [] : payments,
    columns,
    getRowId: (row) => row.id,
    defaultPageSize: 5,
  });

  return (
    <div style={{ display: "flex", flexDirection: "column", alignItems: "flex-start", gap: 8, inlineSize: "100%" }}>
      <Button variant="secondary" onClick={() => setLoading(!loading)}>
        {loading ? "Load rows" : "Start loading again"}
      </Button>
      <DataTable table={table} aria-label="Payments" loading={loading} loadingRows={5} style={{ alignSelf: "stretch" }} />
    </div>
  );
}
