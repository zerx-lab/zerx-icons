<script setup lang="ts">
import { Button, DataTable, useDataTable, type DataTableColumn } from "@zerx-ui/vue";
import { shallowRef } from "vue";
import { payments, type Payment } from "./_data.ts";

const columns: DataTableColumn<Payment>[] = [
  { id: "payer", header: "Payer", grow: true },
  { id: "method", header: "Method" },
  { id: "amount", header: "Amount", type: "number", align: "end" },
  { id: "date", header: "Date", type: "date" },
];

const loading = shallowRef(true);
const none: Payment[] = [];
const table = useDataTable({
  get data() {
    return loading.value ? none : payments;
  },
  columns,
  getRowId: (row) => row.id,
  defaultPageSize: 5,
});
</script>

<template>
  <div style="display: flex; flex-direction: column; align-items: flex-start; gap: 8px; inline-size: 100%">
    <Button variant="secondary" @click="loading = !loading">{{ loading ? "Load rows" : "Start loading again" }}</Button>
    <DataTable :table="table" aria-label="Payments" :loading="loading" :loading-rows="5" style="align-self: stretch" />
  </div>
</template>
