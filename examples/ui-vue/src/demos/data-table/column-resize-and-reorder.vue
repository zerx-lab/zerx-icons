<script setup lang="ts">
import { DataTable, DataTableTitle, DataTableViewOptions, useDataTable, type DataTableColumn } from "@zerx-ui/vue";
import { accounts, plans, type Account } from "./_data.ts";

const columns: DataTableColumn<Account>[] = [
  { id: "company", header: "Company", width: 176 },
  { id: "owner", header: "Owner", width: 144 },
  { id: "plan", header: "Plan", type: "select", options: plans, width: 112 },
  { id: "region", header: "Region", width: 136 },
  { id: "seats", header: "Seats", type: "number", align: "end", width: 88 },
];

const table = useDataTable({
  data: accounts,
  columns,
  getRowId: (row) => row.id,
  defaultPageSize: 6,
  // 打开时 Plan 已经挪到第二列。
  defaultColumnOrder: ["company", "plan", "owner", "region", "seats"],
});
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <div class="zx-data-table-toolbar">
      <DataTableTitle :table="table" as="h2">Accounts</DataTableTitle>
      <DataTableViewOptions :table="table" />
    </div>
    <DataTable :table="table" aria-label="Accounts" resize-columns reorder-columns />
  </div>
</template>
