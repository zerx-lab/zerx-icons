<script setup lang="ts">
import { DataTable, DataTableSearch, DataTableTitle, KbdGroup, useDataTable, type DataTableColumn } from "@zerx-ui/vue";

interface Shortcut {
  id: string;
  action: string;
  keys?: string[];
  children?: Shortcut[];
}

const group = (id: string, action: string, entries: [string, ...string[]][]): Shortcut => ({
  id,
  action,
  children: entries.map(([name, ...keys], index) => ({ id: `${id}-${index}`, action: name, keys })),
});

const shortcuts: Shortcut[] = [
  group("move", "Moving around", [
    ["Previous or next row", "up", "down"],
    ["First or last row", "home", "end"],
    ["Scroll a page", "pageup", "pagedown"],
    ["Into the first row from search or header", "down"],
    ["Open or close a sub-row", "left", "right"],
  ]),
  group("select", "Selecting", [
    ["Select the row", "space"],
    ["Extend the selection", "shift+up", "shift+down"],
    ["Select every row", "mod+a"],
    ["Clear the selection", "escape"],
    ["Actions for the selection", "mod+k"],
  ]),
  group("edit", "Editing", [
    ["Edit the cell", "enter"],
    ["Save and move down", "enter"],
    ["Save and move across", "tab"],
    ["Cancel the edit", "escape"],
  ]),
  group("rows", "Rows", [
    ["Open the row", "enter"],
    ["Row menu", "shift+f10"],
    ["Move the row", "alt+up", "alt+down"],
    ["Undo", "mod+z"],
    ["Redo", "mod+shift+z"],
  ]),
  group("columns", "Columns and views", [
    ["Sort by another column too", "shift+enter"],
    ["Move a column in the menu", "alt+up", "alt+down"],
    ["Move a view tab", "alt+left", "alt+right"],
  ]),
];

const columns: DataTableColumn<Shortcut>[] = [
  { id: "action", header: "Action", grow: true, sortable: false, filterable: false },
  {
    id: "keys",
    header: "Keys",
    sortable: false,
    filterable: false,
    align: "end",
    value: (row) => row.keys?.join(" ") ?? "",
  },
];

const table = useDataTable({
  data: shortcuts,
  columns,
  getRowId: (row) => row.id,
  getSubRows: (row) => row.children,
  defaultExpanded: true,
  defaultPageSize: 100,
});
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <div class="zx-data-table-toolbar">
      <DataTableTitle :table="table" as="h2">Keyboard shortcuts</DataTableTitle>
      <DataTableSearch :table="table" placeholder="Search shortcuts…" />
    </div>
    <DataTable :table="table" aria-label="Keyboard shortcuts" :row-hover="false" size="compact">
      <template #cell-keys="{ row }">
        <span style="display: inline-flex; gap: 4px">
          <KbdGroup v-for="keys in (row as Shortcut).keys" :key="keys" :keys="keys" />
        </span>
      </template>
    </DataTable>
  </div>
</template>
