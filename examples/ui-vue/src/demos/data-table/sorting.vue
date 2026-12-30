<script setup lang="ts">
import { DataTable, useDataTable, type DataTableColumn } from "@zerx-ui/vue";
import { payments, type Payment } from "./_data.ts";

const columns: DataTableColumn<Payment>[] = [
  { id: "payer", header: "Payer", grow: true },
  { id: "method", header: "Method" },
  { id: "amount", header: "Amount", type: "number", align: "end" },
  { id: "date", header: "Date", type: "date" },
];

const table = useDataTable({
  data: payments,
  columns,
  getRowId: (row) => row.id,
  defaultSorting: [{ id: "amount", desc: true }],
});
</script>

<template>
  <DataTable :table="table" aria-label="Payments">
    <template #cell-amount="{ row }">${{ (row as Payment).amount.toLocaleString("en-US") }}</template>
  </DataTable>
</template>
