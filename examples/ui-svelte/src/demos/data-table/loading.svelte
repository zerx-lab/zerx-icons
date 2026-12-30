<script lang="ts">
  import { Button, DataTable, useDataTable, type DataTableColumn } from "@zerx-ui/svelte";
  import { payments, type Payment } from "./_data";

  const columns: DataTableColumn<Payment>[] = [
    { id: "payer", header: "Payer", grow: true },
    { id: "method", header: "Method" },
    { id: "amount", header: "Amount", type: "number", align: "end" },
    { id: "date", header: "Date", type: "date" },
  ];

  let loading = $state(true);
  const table = useDataTable({
    get data() {
      return loading ? [] : payments;
    },
    columns,
    getRowId: (row) => row.id,
    defaultPageSize: 5,
  });
</script>

<div style="display: flex; flex-direction: column; align-items: flex-start; gap: 8px; inline-size: 100%">
  <Button variant="secondary" onClick={() => (loading = !loading)}>
    {loading ? "Load rows" : "Start loading again"}
  </Button>
  <DataTable {table} aria-label="Payments" {loading} loadingRows={5} style="align-self: stretch" />
</div>
