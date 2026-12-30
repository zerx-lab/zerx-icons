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
} from "@zerx-ui/react";
import { Icon } from "@zerx-ui/react/icon";
import { members, roles, teams, type Member } from "./_data.ts";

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
  return <Table key={`${props.subRows}-${props.pageSize}`} {...props} />;
}

function Table({
  title = true,
  search = "column",
  filters = true,
  savedViews = true,
  columnsMenu = true,
  newItemButton = false,
  headerIcons = false,
  resizeColumns = true,
  reorderColumns = true,
  stickyLeft = true,
  stickyRight = true,
  rowSelection = true,
  rowActions = true,
  reorderRows = false,
  subRows = false,
  editableCells = false,
  textWrap = false,
  cellAlign = "auto",
  rowHover = "auto",
  pagination = true,
  pageSize = "10",
  loading = false,
  size = "default",
}: Props) {
  const data = useUndoableRows(subRows ? grouped : people, { getId: (row) => row.id });
  function editCell(rowId: string, columnId: string, value: unknown): void {
    const change = (row: Person) => ({ ...row, [columnId]: value });
    data.apply("Edited a row", (rows) => changeRows(rows, [rowId], change), `edit:${rowId}:${columnId}`);
  }
  function remove(ids: string[]): void {
    data.apply("Removed rows", (rows) => changeRows(rows, ids, () => undefined));
  }
  const icon = (glyph: Glyph) => (headerIcons ? <Icon glyph={glyph} /> : undefined);

  const columns: DataTableColumn<Person>[] = [
    ...(reorderRows ? [rowHandleColumn<Person>()] : []),
    ...(rowSelection ? [selectColumn<Person>()] : []),
    { id: "name", header: "Name", icon: icon(circle), width: 168, hideable: false, editable: editableCells },
    { id: "role", header: "Role", icon: icon(pin), type: "select", options: roles, editable: editableCells },
    { id: "team", header: "Team", icon: icon(circle), type: "select", options: teams, editable: editableCells },
    { id: "email", header: "Email", icon: icon(file), width: 184 },
    { id: "joined", header: "Joined", icon: icon(calendar), type: "date", editable: editableCells },
    ...(textWrap
      ? [{ id: "note", header: "Note", icon: icon(file), width: 240, lines: "wrap" as const, editable: editableCells }]
      : []),
    ...(rowActions
      ? [
          rowActionsColumn<Person>((row) => [
            { label: "Copy email", icon: <Icon glyph={copy} />, onSelect: () => void navigator.clipboard.writeText(row.email) },
            { label: "Remove", icon: <Icon glyph={trash} />, destructive: true, onSelect: () => remove([row.id]) },
          ]),
        ]
      : []),
  ];

  const table = useDataTable({
    data: data.rows,
    columns,
    getRowId: (row) => row.id,
    getSubRows: subRows ? (row) => row.children : undefined,
    defaultPageSize: pagination ? Number(pageSize) : people.length + 1,
    pinning: stickyLeft || stickyRight,
    defaultColumnPinning: {
      left: stickyLeft ? ["__handle", "__select", "name"] : [],
      right: stickyRight ? ["__actions"] : [],
    },
  });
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

  return (
    <div style={{ display: "flex", flexDirection: "column", gap: 8, inlineSize: "100%" }}>
      <div className="zx-data-table-toolbar">
        {title && (
          <DataTableTitle table={table} as="h2" size={size}>
            Team
          </DataTableTitle>
        )}
        <div className="zx-data-table-actions">
          {filters && <DataTableFilters table={table} size={size} />}
          {columnsMenu && <DataTableViewOptions table={table} size={size} />}
          {search !== "none" && (
            <DataTableSearch
              table={table}
              column={search === "column" ? "name" : undefined}
              placeholder={search === "column" ? "Search names…" : "Search everything…"}
              size={size}
            />
          )}
          {newItemButton && (
            <Button variant="tertiary" size={size === "compact" ? "compact" : undefined} leadingIcon={<Icon glyph={plus} />} onClick={addRow}>
              New item
            </Button>
          )}
        </div>
      </div>
      {savedViews && (
        <>
          <DataTableViews views={views} size={size} />
          {views.dirty && (
            <Button variant="ghost" style={{ alignSelf: "flex-start" }} onClick={views.save}>
              Save view
            </Button>
          )}
        </>
      )}
      {filters && <DataTableFilterChips table={table} size={size} />}
      <DataTable
        table={table}
        size={size}
        aria-label="Team members"
        resizeColumns={resizeColumns}
        reorderColumns={reorderColumns}
        cellAlign={cellAlign}
        rowHover={rowHover === "auto" ? undefined : rowHover === "on"}
        loading={loading}
        onCellEdit={
          editableCells ? ({ rowId, columnId, value }) => editCell(rowId, columnId, value) : undefined
        }
        onRowReorder={
          reorderRows ? (move) => data.apply("Moved rows", (rows) => moveRows(rows, move)) : undefined
        }
        onUndo={data.undo}
        onRedo={data.redo}
      />
      {pagination && <DataTablePagination table={table} size={size} />}
      {rowSelection && (
        <DataTableSelectionBar
          table={table}
          size={size}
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
      )}
    </div>
  );
}
