import { Clipboard, signal, View } from "nsh";
import {
  Button,
  DataTable,
  DataTableFilterChips,
  DataTableFilters,
  DataTablePagination,
  DataTableProvider,
  DataTableSaveView,
  DataTableSearch,
  DataTableSelectionBar,
  DataTableTitle,
  DataTableViewOptions,
  DataTableViews,
  Icon,
  type DataTableColumn,
  type Glyph,
  type Size,
} from "zerx-ui-nsh";
import { members, roles, teams, type Member } from "./_data";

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
  size?: Size;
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

/** 子行存在父行的 `children` 里,删除要落到那一层。 */
function without(rows: Person[], ids: string[]): Person[] {
  return rows.flatMap((row) => {
    if (ids.includes(row.id)) return [];
    return [row.children ? { ...row, children: without(row.children, ids) } : row];
  });
}

function TeamTable(input: { options: Props }) {
  const props = input.options;
  const data = signal<Person[]>(props.subRows ? grouped : people);
  const selected = signal<string[]>([]);
  const page = signal(0);
  const size = () => props.size ?? "default";
  const search = () => props.search ?? "column";
  const icon = (glyph: Glyph) => (props.headerIcons ? glyph : undefined);
  const editable = () => props.editableCells ?? false;

  const columns = (): DataTableColumn[] => [
    ...(props.reorderRows ? [{ id: "__handle", helper: "handle" as const }] : []),
    ...((props.rowSelection ?? true) ? [{ id: "__select", helper: "select" as const }] : []),
    { id: "name", header: "Name", icon: icon("circle"), width: 168, hideable: false, editable: editable() },
    { id: "role", header: "Role", icon: icon("pin"), type: "select", options: roles, editable: editable() },
    { id: "team", header: "Team", icon: icon("circle"), type: "select", options: teams, editable: editable() },
    { id: "email", header: "Email", icon: icon("file"), width: 184 },
    { id: "joined", header: "Joined", icon: icon("calendar"), type: "date", editable: editable() },
    ...(props.textWrap
      ? [{ id: "note", header: "Note", icon: icon("file"), width: 240, lines: "wrap" as const, editable: editable() }]
      : []),
    ...((props.rowActions ?? true)
      ? [
          {
            id: "__actions",
            helper: "actions" as const,
            actions: [
              { value: "copy", label: "Copy email", icon: "copy" as const },
              { value: "remove", label: "Remove", icon: "trash" as const, destructive: true },
            ],
          },
        ]
      : []),
  ];

  function addRow(): void {
    data.set([
      {
        id: `new-${data().length + 1}`,
        name: "New teammate",
        email: "new@acme.co",
        role: "Member",
        team: "Design",
        joined: "2026-12-30",
        note: "Just added.",
      },
      ...data(),
    ]);
    page.set(0);
  }

  return (
    <DataTableProvider
      data={data()}
      columns={columns()}
      subRows={props.subRows ? "children" : ""}
      defaultPageSize={(props.pagination ?? true) ? Number(props.pageSize ?? "10") : people.length + 1}
      pageIndex={page()}
      onPageIndexChange={({ page: next }) => page.set(next)}
      pinning={(props.stickyLeft ?? true) || (props.stickyRight ?? true)}
      defaultColumnPinning={{
        left: (props.stickyLeft ?? true) ? ["__handle", "__select", "name"] : [],
        right: (props.stickyRight ?? true) ? ["__actions"] : [],
      }}
      rowSelection={selected()}
      onRowSelectionChange={({ ids }) => selected.set(ids)}
      onDataChange={({ rows }) => data.set(rows as Person[])}
    >
      <View class="flex-row flex-wrap items-center gap-1 mb-1">
        {(props.title ?? true) && (
          <View class="mr-auto">
            <DataTableTitle as="h2" size={size()}>
              Team
            </DataTableTitle>
          </View>
        )}
        <View class="min-w-0 grow shrink basis-72 flex-row items-center justify-end gap-1">
          {(props.filters ?? true) && <DataTableFilters size={size()} />}
          {(props.columnsMenu ?? true) && <DataTableViewOptions size={size()} />}
          {search() !== "none" && (
            <DataTableSearch
              column={search() === "column" ? "name" : ""}
              placeholder={search() === "column" ? "Search names…" : "Search everything…"}
              size={size()}
            />
          )}
          {props.newItemButton && (
            <Button
              variant="tertiary"
              size={size() === "compact" ? "compact" : undefined}
              leadingIcon={<Icon name="plus" />}
              onClick={addRow}
            >
              New item
            </Button>
          )}
        </View>
      </View>
      {(props.savedViews ?? true) && (
        <>
          <DataTableViews size={size()} />
          <DataTableSaveView />
        </>
      )}
      {(props.filters ?? true) && <DataTableFilterChips size={size()} />}
      <DataTable
        size={size()}
        ariaLabel="Team members"
        resizeColumns={props.resizeColumns ?? true}
        reorderColumns={props.reorderColumns ?? true}
        cellAlign={props.cellAlign ?? "auto"}
        rowHover={(props.rowHover ?? "auto") === "auto" ? undefined : props.rowHover === "on"}
        loading={props.loading ?? false}
        onRowAction={({ call }) => {
          if (call.value === "copy") void Clipboard.writeText((call.row as Person).email);
          else data.set(without(data(), [call.rowId]));
        }}
      />
      {(props.pagination ?? true) && <DataTablePagination size={size()} />}
      {(props.rowSelection ?? true) && (
        <DataTableSelectionBar
          size={size()}
          actions={[{ value: "remove", label: "Remove from team", icon: "trash", destructive: true }]}
          onAction={({ call }) => {
            data.set(without(data(), call.rowIds));
            selected.set([]);
          }}
        />
      )}
    </DataTableProvider>
  );
}

export default function Playground(props: Props) {
  // 数据、每页行数和固定列只在挂载时取一次,换了结构就重新挂载。
  return (
    <View class="w-full">
      <Each of={[`${props.subRows}-${props.pageSize}`]}>{() => <TeamTable options={props} />}</Each>
    </View>
  );
}
