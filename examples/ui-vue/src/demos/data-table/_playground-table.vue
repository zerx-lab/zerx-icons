<script setup lang="ts">
import { calendar, circle, copy, file, pin, plus, trash, type Glyph } from "@zerx-ui/core/glyphs";
import {
  Button,
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTablePagination,
  DataTableSearch,
  DataTableSelectionBar,
  DataTableTitle,
  DataTableViewOptions,
  DataTableViews,
  moveRows,
  rowActionsColumn,
  rowHandleColumn,
  selectColumn,
  useDataTable,
  useDataTableViews,
  useUndoableRows,
  type DataTableColumn,
  type DataTableRowMove,
} from "@zerx-ui/vue";
import Icon from "@zerx-ui/vue/Icon.vue";
import { h } from "vue";
import { members, roles, teams, type Member } from "./_data.ts";

/** 默认值在 `playground.vue`,这里总是传全。 */
const props = defineProps<{
  title: boolean;
  search: "column" | "all" | "none";
  filters: boolean;
  savedViews: boolean;
  columnsMenu: boolean;
  newItemButton: boolean;
  headerIcons: boolean;
  resizeColumns: boolean;
  reorderColumns: boolean;
  stickyLeft: boolean;
  stickyRight: boolean;
  rowSelection: boolean;
  rowActions: boolean;
  reorderRows: boolean;
  subRows: boolean;
  editableCells: boolean;
  textWrap: boolean;
  cellAlign: "auto" | "center" | "top";
  rowHover: "auto" | "on" | "off";
  pagination: boolean;
  pageSize: "10" | "5" | "20" | "50";
  loading: boolean;
  size: "default" | "compact";
}>();

interface Person extends Member {
  note: string;
  children?: Person[];
}

const notes = [
  "Leads the design reviews and keeps the component library tidy.",
  "On call this week.",
  "Running the spring campaign with two agencies, so replies may take a day.",
  "Mentoring the new hires.",
];

const people: Person[] = members.map((member, index) => ({ ...member, note: notes[index % notes.length] as string }));

/** 子行示例:按团队分组,组行是该团队的第一个人。 */
const grouped: Person[] = teams.flatMap((team) => {
  const [lead, ...rest] = people.filter((person) => person.team === team);
  return lead ? [{ ...lead, children: rest }] : [];
});

/** 子行存在父行的 `children` 里,改动要落到那一层;`change` 返回 undefined 表示删除。 */
function changeRows(rows: Person[], ids: string[], change: (row: Person) => Person | undefined): Person[] {
  return rows.flatMap((row) => {
    const next = ids.includes(row.id) ? change(row) : row;
    if (!next) return [];
    return [next.children ? { ...next, children: changeRows(next.children, ids, change) } : next];
  });
}

const data = useUndoableRows(props.subRows ? grouped : people, { getId: (row) => row.id });
function editCell(rowId: string, columnId: string, value: unknown): void {
  const change = (row: Person) => ({ ...row, [columnId]: value });
  data.apply("Edited a row", (rows) => changeRows(rows, [rowId], change), `edit:${rowId}:${columnId}`);
}
function remove(ids: string[]): void {
  data.apply("Removed rows", (rows) => changeRows(rows, ids, () => undefined));
}
const icon = (glyph: Glyph) => (props.headerIcons ? h(Icon, { glyph }) : undefined);
const CopyIcon = () => h(Icon, { glyph: copy });
const TrashIcon = () => h(Icon, { glyph: trash });

const columns = (): DataTableColumn<Person>[] => {
  const editable = props.editableCells;
  return [
    ...(props.reorderRows ? [rowHandleColumn<Person>()] : []),
    ...(props.rowSelection ? [selectColumn<Person>()] : []),
    { id: "name", header: "Name", icon: icon(circle), width: 168, hideable: false, editable },
    { id: "role", header: "Role", icon: icon(pin), type: "select", options: roles, editable },
    { id: "team", header: "Team", icon: icon(circle), type: "select", options: teams, editable },
    { id: "email", header: "Email", icon: icon(file), width: 184 },
    { id: "joined", header: "Joined", icon: icon(calendar), type: "date", editable },
    ...(props.textWrap
      ? [{ id: "note", header: "Note", icon: icon(file), width: 240, lines: "wrap" as const, editable }]
      : []),
    ...(props.rowActions
      ? [
          rowActionsColumn<Person>((row) => [
            { label: "Copy email", icon: CopyIcon, onSelect: () => void navigator.clipboard.writeText(row.email) },
            { label: "Remove", icon: TrashIcon, destructive: true, onSelect: () => remove([row.id]) },
          ]),
        ]
      : []),
  ];
};

const table = useDataTable(() => ({
  data: data.rows,
  columns: columns(),
  getRowId: (row: Person) => row.id,
  getSubRows: props.subRows ? (row: Person) => row.children : undefined,
  defaultPageSize: props.pagination ? Number(props.pageSize) : people.length + 1,
  pinning: props.stickyLeft || props.stickyRight,
  defaultColumnPinning: {
    left: props.stickyLeft ? ["__handle", "__select", "name"] : [],
    right: props.stickyRight ? ["__actions"] : [],
  },
}));
const views = useDataTableViews({ table });

function addRow(): void {
  const id = `new-${data.rows.length + 1}`;
  data.insert([
    {
      id,
      name: "New teammate",
      email: "new@acme.co",
      role: "Member",
      team: "Design",
      joined: "2026-12-30",
      note: "Just added.",
    },
  ]);
  table.setPageIndex(0);
}

function edit({ rowId, columnId, value }: { rowId: string; columnId: string; value: unknown }): void {
  editCell(rowId, columnId, value);
}
function reorder(move: DataTableRowMove<unknown>): void {
  data.apply("Moved rows", (rows) => moveRows(rows, move as DataTableRowMove<Person>));
}

const actions = (rows: Person[]) => [
  {
    value: "remove",
    label: "Remove from team",
    icon: TrashIcon,
    destructive: true,
    onSelect: () => {
      remove(rows.map((row) => row.id));
      table.clearSelection();
    },
  },
];
</script>

<template>
  <div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
    <div class="zx-data-table-toolbar">
      <DataTableTitle v-if="props.title" :table="table" as="h2" :size="props.size">Team</DataTableTitle>
      <div class="zx-data-table-actions">
        <DataTableFilters v-if="props.filters" :table="table" :size="props.size" />
        <DataTableViewOptions v-if="props.columnsMenu" :table="table" :size="props.size" />
        <DataTableSearch
          v-if="props.search !== 'none'"
          :table="table"
          :column="props.search === 'column' ? 'name' : undefined"
          :placeholder="props.search === 'column' ? 'Search names…' : 'Search everything…'"
          :size="props.size"
        />
        <Button
          v-if="props.newItemButton"
          variant="tertiary"
          :size="props.size === 'compact' ? 'compact' : undefined"
          @click="addRow"
        >
          <template #leadingIcon><Icon :glyph="plus" /></template>
          New item
        </Button>
      </div>
    </div>
    <template v-if="props.savedViews">
      <DataTableViews :views="views" :size="props.size" />
      <Button v-if="views.dirty" variant="ghost" style="align-self: flex-start" @click="views.save()">Save view</Button>
    </template>
    <DataTableFilterChips v-if="props.filters" :table="table" :size="props.size" />
    <DataTable
      :table="table"
      :size="props.size"
      aria-label="Team members"
      :resize-columns="props.resizeColumns"
      :reorder-columns="props.reorderColumns"
      :cell-align="props.cellAlign"
      :row-hover="props.rowHover === 'auto' ? undefined : props.rowHover === 'on'"
      :loading="props.loading"
      :onCellEdit="props.editableCells ? edit : undefined"
      :onRowReorder="props.reorderRows ? reorder : undefined"
      @undo="data.undo()"
      @redo="data.redo()"
    />
    <DataTablePagination v-if="props.pagination" :table="table" :size="props.size" />
    <DataTableSelectionBar v-if="props.rowSelection" :table="table" :size="props.size" :actions="actions" />
  </div>
</template>
