<script lang="ts">
  import {
    DataTable,
    DataTableFilterChips,
    DataTableFilters,
    DataTablePagination,
    DataTableSearch,
    DataTableTitle,
    useDataTable,
    type DataTableColumn,
  } from "@zerx-ui/svelte";
  import { invoices, invoiceStatuses, type Invoice } from "./_data";

  const columns: DataTableColumn<Invoice>[] = [
    { id: "id", header: "Invoice", width: 104 },
    { id: "client", header: "Client", grow: true },
    { id: "status", header: "Status", type: "select", options: invoiceStatuses },
    { id: "amount", header: "Amount", type: "number", align: "end", cell: amount },
    { id: "issued", header: "Issued", type: "date" },
  ];

  const table = useDataTable({
    data: invoices,
    columns,
    getRowId: (row) => row.id,
    defaultColumnFilters: [
      { id: "status", value: { kind: "options", values: ["Open", "Overdue", "Paid"] } },
      { id: "amount", value: { kind: "number", min: 900 } },
    ],
  });
</script>

{#snippet amount(row: Invoice)}${row.amount.toLocaleString("en-US")}{/snippet}

<div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
  <div class="zx-data-table-toolbar">
    <DataTableTitle {table} as="h2">Invoices</DataTableTitle>
    <DataTableFilters {table} />
    <DataTableSearch {table} column="client" placeholder="Search clients…" />
  </div>
  <DataTableFilterChips {table} />
  <DataTable {table} aria-label="Invoices" />
  <DataTablePagination {table} />
</div>
