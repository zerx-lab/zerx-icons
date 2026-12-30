<script setup lang="ts">
import { copy, trash } from "@zerx-ui/core/glyphs";
import {
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTablePagination,
  DataTableSelectionBar,
  DataTableTitle,
  rowActionsColumn,
  selectColumn,
  useDataTable,
  useUndoableRows,
  type DataTableColumn,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { h } from "vue";
import { members, roles, teams, type Member } from "./_data.ts";

const columns: DataTableColumn<Member>[] = [
  selectColumn<Member>(),
  { id: "name", header: "Name", grow: true, hideable: false },
  { id: "role", header: "Role", type: "select", options: roles },
  { id: "team", header: "Team", type: "select", options: teams },
  { id: "joined", header: "Joined", type: "date" },
];

const CopyIcon = () => h(Icon, { glyph: copy });
const TrashIcon = () => h(Icon, { glyph: trash });

const data = useUndoableRows(members, { getId: (row) => row.id });
const table = useDataTable({
  get data() {
    return data.rows;
  },
  getRowId: (row) => row.id,
  defaultRowSelection: ["m2", "m3", "m5"],
  columns: [
    ...columns,
    rowActionsColumn<Member>((row) => [
      { label: "Copy email", icon: CopyIcon, onSelect: () => void navigator.clipboard.writeText(row.email) },
      { label: "Remove", icon: TrashIcon, destructive: true, onSelect: () => data.remove([row.id]) },
    ]),
  ],
});

const actions = (rows: Member[]) => [
  {
    value: "copy",
    label: "Copy emails",
    icon: CopyIcon,
    onSelect: () => void navigator.clipboard.writeText(rows.map((row) => row.email).join(", ")),
  },
  {
    value: "remove",
    label: "Remove from team",
    icon: TrashIcon,
    destructive: true,
    onSelect: () => {
      data.remove(rows.map((row) => row.id));
      table.clearSelection();
    },
  },
];
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <div class="zx-data-table-toolbar">
      <DataTableTitle :table="table" as="h2">Team</DataTableTitle>
      <DataTableFilters :table="table" />
    </div>
    <DataTableFilterChips :table="table" />
    <DataTable :table="table" aria-label="Team members" @undo="data.undo()" @redo="data.redo()" />
    <DataTablePagination :table="table" />
    <DataTableSelectionBar :table="table" :actions="actions" />
  </div>
</template>
