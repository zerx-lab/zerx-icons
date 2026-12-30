<script lang="ts">
  import { DataTable, useDataTable, type DataTableColumn } from "@zerx-ui/svelte";
  import { payments, type Payment } from "./_data";

  const columns: DataTableColumn<Payment>[] = [
    { id: "payer", header: "Payer", grow: true },
    { id: "method", header: "Method" },
    { id: "amount", header: "Amount", type: "number", align: "end", cell: amount },
    { id: "date", header: "Date", type: "date" },
  ];

  const table = useDataTable({
    data: payments,
    columns,
    getRowId: (row) => row.id,
    defaultSorting: [{ id: "amount", desc: true }],
  });
</script>

{#snippet amount(row: Payment)}${row.amount.toLocaleString("en-US")}{/snippet}

<DataTable {table} aria-label="Payments" />
