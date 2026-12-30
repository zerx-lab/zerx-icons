import { View } from "nsh";
import {
  DataTable,
  DataTableProvider,
  DataTableSearch,
  DataTableTitle,
  KbdGroup,
  type DataTableColumn,
} from "zerx-ui-nsh";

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

const columns: DataTableColumn[] = [
  { id: "action", header: "Action", grow: true, sortable: false, filterable: false },
  {
    id: "keys",
    header: "Keys",
    sortable: false,
    filterable: false,
    align: "end",
    cell: ({ value }) => (
      // React 里这一组按基线排进行内,单元格内容高 18.5px
      <View class="flex-row gap-1 pt-[0.5px]">
        {(value as string[] | undefined)?.map((keys) => <KbdGroup keys={keys} />)}
      </View>
    ),
  },
];

export default function KeyboardShortcuts() {
  return (
    <View class="w-full gap-2">
      <DataTableProvider
        data={shortcuts}
        columns={columns}
        subRows="children"
        defaultExpanded={true}
        defaultPageSize={100}
      >
        <View class="mb-1 flex-row flex-wrap items-center gap-1">
          <View class="mr-auto">
            <DataTableTitle as="h2">Keyboard shortcuts</DataTableTitle>
          </View>
          <DataTableSearch placeholder="Search shortcuts…" />
        </View>
        <DataTable ariaLabel="Keyboard shortcuts" rowHover={false} size="compact" />
      </DataTableProvider>
    </View>
  );
}
