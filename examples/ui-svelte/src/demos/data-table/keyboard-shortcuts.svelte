<script lang="ts">
  import {
    DataTable,
    DataTableSearch,
    DataTableTitle,
    KbdGroup,
    useDataTable,
    type DataTableColumn,
  } from "@zerx-ui/svelte";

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
      cell: keysCell,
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

{#snippet keysCell(row: Shortcut)}
  <span style="display: inline-flex; gap: 4px">
    {#each row.keys ?? [] as keys (keys)}
      <KbdGroup {keys} />
    {/each}
  </span>
{/snippet}

<div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
  <div class="zx-data-table-toolbar">
    <DataTableTitle {table} as="h2">Keyboard shortcuts</DataTableTitle>
    <DataTableSearch {table} placeholder="Search shortcuts…" />
  </div>
  <DataTable {table} aria-label="Keyboard shortcuts" rowHover={false} size="compact" />
</div>
