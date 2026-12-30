import { calendar, circle, copy, file, pin, plus, trash, type Glyph } from "@zerx-ui/core/glyphs";
import {
  Button,
  createDataTable,
  createDataTableViews,
  createUndoableRows,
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
  type DataTableColumn,
} from "@zerx-ui/solid";
import { createMemo, mergeProps, Show } from "solid-js";
import { members, roles, teams, type Member } from "./_data.ts";
import { Icon } from "./_icon.tsx";

interface Props {
  title?: boolean;
  search?: "column" | "all" | "none";
  filters?: boolean;
  savedViews?: boolean;
  columnsMenu?: boolean;
  newItemButton?: boolean;
  headerIcons?: boolean;
  resizeColumns?: boolean;
  reorderColumns?: boolean;
  stickyLeft?: boolean;
  stickyRight?: boolean;
  rowSelection?: boolean;
  rowActions?: boolean;
  reorderRows?: boolean;
  subRows?: boolean;
  editableCells?: boolean;
  textWrap?: boolean;
  cellAlign?: "auto" | "center" | "top";
  rowHover?: "auto" | "on" | "off";
  pagination?: boolean;
  pageSize?: "10" | "5" | "20" | "50";
  loading?: boolean;
  size?: "default" | "compact";
}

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

export default function Playground(props: Props) {
  // 列定义和每页行数只在挂载时取一次,换了结构就重新挂载。
  return (
    <Show keyed when={`${props.subRows}-${props.pageSize}`}>
      {(_) => <Table {...props} />}
    </Show>
  );
}

function Table(initial: Props) {
  const props = mergeProps(
    {
      title: true,
      search: "column" as const,
      filters: true,
      savedViews: true,
      columnsMenu: true,
      newItemButton: false,
      headerIcons: false,
      resizeColumns: true,
      reorderColumns: true,
      stickyLeft: true,
      stickyRight: true,
      rowSelection: true,
      rowActions: true,
      reorderRows: false,
      subRows: false,
      editableCells: false,
      textWrap: false,
      cellAlign: "auto" as const,
      rowHover: "auto" as const,
      pagination: true,
      pageSize: "10" as const,
      loading: false,
      size: "default" as const,
    },
    initial,
  );
  const data = createUndoableRows(props.subRows ? grouped : people, { getId: (row) => row.id });
  function editCell(rowId: string, columnId: string, value: unknown): void {
    const change = (row: Person) => ({ ...row, [columnId]: value });
    data.apply("Edited a row", (rows) => changeRows(rows, [rowId], change), `edit:${rowId}:${columnId}`);
  }
  function remove(ids: string[]): void {
    data.apply("Removed rows", (rows) => changeRows(rows, ids, () => undefined));
  }
  const icon = (glyph: Glyph) => (props.headerIcons ? <Icon glyph={glyph} /> : undefined);

  // 图标写成 getter:表头和菜单各要一份节点。
  const columns = createMemo<DataTableColumn<Person>[]>(() => [
    ...(props.reorderRows ? [rowHandleColumn<Person>()] : []),
    ...(props.rowSelection ? [selectColumn<Person>()] : []),
    {
      id: "name",
      header: "Name",
      get icon() {
        return icon(circle);
      },
      width: 168,
      hideable: false,
      editable: props.editableCells,
    },
    {
      id: "role",
      header: "Role",
      get icon() {
        return icon(pin);
      },
      type: "select",
      options: roles,
      editable: props.editableCells,
    },
    {
      id: "team",
      header: "Team",
      get icon() {
        return icon(circle);
      },
      type: "select",
      options: teams,
      editable: props.editableCells,
    },
    {
      id: "email",
      header: "Email",
      get icon() {
        return icon(file);
      },
      width: 184,
    },
    {
      id: "joined",
      header: "Joined",
      get icon() {
        return icon(calendar);
      },
      type: "date",
      editable: props.editableCells,
    },
    ...(props.textWrap
      ? [
          {
            id: "note",
            header: "Note",
            get icon() {
              return icon(file);
            },
            width: 240,
            lines: "wrap" as const,
            editable: props.editableCells,
          },
        ]
      : []),
    ...(props.rowActions
      ? [
          rowActionsColumn<Person>((row) => [
            { label: "Copy email", icon: <Icon glyph={copy} />, onSelect: () => void navigator.clipboard.writeText(row.email) },
            { label: "Remove", icon: <Icon glyph={trash} />, destructive: true, onSelect: () => remove([row.id]) },
          ]),
        ]
      : []),
  ]);

  const table = createDataTable<Person>({
    get data() {
      return data.rows;
    },
    get columns() {
      return columns();
    },
    getRowId: (row) => row.id,
    getSubRows: props.subRows ? (row) => row.children : undefined,
    defaultPageSize: props.pagination ? Number(props.pageSize) : people.length + 1,
    get pinning() {
      return props.stickyLeft || props.stickyRight;
    },
    defaultColumnPinning: {
      left: props.stickyLeft ? ["__handle", "__select", "name"] : [],
      right: props.stickyRight ? ["__actions"] : [],
    },
  });
  const views = createDataTableViews({ table });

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

  return (
    <div style={{ display: "flex", "flex-direction": "column", gap: "8px", "inline-size": "100%" }}>
      <div class="zx-data-table-toolbar">
        <Show when={props.title}>
          <DataTableTitle table={table} as="h2" size={props.size}>
            Team
          </DataTableTitle>
        </Show>
        <div class="zx-data-table-actions">
          <Show when={props.filters}>
            <DataTableFilters table={table} size={props.size} />
          </Show>
          <Show when={props.columnsMenu}>
            <DataTableViewOptions table={table} size={props.size} />
          </Show>
          <Show when={props.search !== "none"}>
            <DataTableSearch
              table={table}
              column={props.search === "column" ? "name" : undefined}
              placeholder={props.search === "column" ? "Search names…" : "Search everything…"}
              size={props.size}
            />
          </Show>
          <Show when={props.newItemButton}>
            <Button
              variant="tertiary"
              size={props.size === "compact" ? "compact" : undefined}
              leadingIcon={<Icon glyph={plus} />}
              onClick={addRow}
            >
              New item
            </Button>
          </Show>
        </div>
      </div>
      <Show when={props.savedViews}>
        <DataTableViews views={views} size={props.size} />
        <Show when={views.dirty}>
          <Button variant="ghost" style={{ "align-self": "flex-start" }} onClick={() => views.save()}>
            Save view
          </Button>
        </Show>
      </Show>
      <Show when={props.filters}>
        <DataTableFilterChips table={table} size={props.size} />
      </Show>
      <DataTable
        table={table}
        size={props.size}
        aria-label="Team members"
        resizeColumns={props.resizeColumns}
        reorderColumns={props.reorderColumns}
        cellAlign={props.cellAlign}
        rowHover={props.rowHover === "auto" ? undefined : props.rowHover === "on"}
        loading={props.loading}
        onCellEdit={
          props.editableCells ? ({ rowId, columnId, value }) => editCell(rowId, columnId, value) : undefined
        }
        onRowReorder={
          props.reorderRows ? (move) => data.apply("Moved rows", (rows) => moveRows(rows, move)) : undefined
        }
        onUndo={data.undo}
        onRedo={data.redo}
      />
      <Show when={props.pagination}>
        <DataTablePagination table={table} size={props.size} />
      </Show>
      <Show when={props.rowSelection}>
        <DataTableSelectionBar
          table={table}
          size={props.size}
          actions={(rows) => [
            {
              value: "remove",
              label: "Remove from team",
              icon: <Icon glyph={trash} />,
              destructive: true,
              onSelect: () => {
                remove(rows.map((row) => row.id));
                table.clearSelection();
              },
            },
          ]}
        />
      </Show>
    </div>
  );
}
