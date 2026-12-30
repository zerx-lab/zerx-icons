<script setup lang="ts">
import {
  Button,
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTableTitle,
  DataTableViewOptions,
  DataTableViews,
  useDataTable,
  useDataTableViews,
  type DataTableColumn,
  type DataTableView,
} from "@zerx-ui/vue";
import { invoices, invoiceStatuses, type Invoice } from "./_data.ts";

const columns: DataTableColumn<Invoice>[] = [
  { id: "id", header: "Invoice", width: 104 },
  { id: "client", header: "Client", grow: true },
  { id: "status", header: "Status", type: "select", options: invoiceStatuses },
  { id: "amount", header: "Amount", type: "number", align: "end" },
  { id: "issued", header: "Issued", type: "date" },
];

const views: DataTableView[] = [
  {
    id: "overdue",
    name: "Overdue",
    state: {
      columnFilters: [{ id: "status", value: { kind: "options", values: ["Overdue"] } }],
      search: "",
      sorting: [],
      columnVisibility: {},
    },
  },
  {
    id: "large",
    name: "Over $3,000",
    state: {
      columnFilters: [{ id: "amount", value: { kind: "number", min: 3000 } }],
      search: "",
      sorting: [{ id: "amount", desc: true }],
      columnVisibility: { issued: false },
    },
  },
];

const table = useDataTable({ data: invoices, columns, getRowId: (row) => row.id, defaultPageSize: 6 });
const saved = useDataTableViews({ table, defaultViews: views });
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <div class="zx-data-table-toolbar">
      <DataTableTitle :table="table" as="h2">Invoices</DataTableTitle>
      <DataTableFilters :table="table" />
      <DataTableViewOptions :table="table" />
    </div>
    <DataTableViews :views="saved" />
    <DataTableFilterChips :table="table">
      <template #actions>
        <Button v-if="saved.dirty" variant="ghost" @click="saved.save()">Save view</Button>
      </template>
    </DataTableFilterChips>
    <DataTable :table="table" aria-label="Invoices" />
  </div>
</template>
