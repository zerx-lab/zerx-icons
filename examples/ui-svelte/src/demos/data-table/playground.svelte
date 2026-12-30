<script lang="ts">
  import { calendar, circle, copy, file, pin, plus, trash } from "@zerx-ui/core/glyphs";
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
  } from "@zerx-ui/svelte";
  import { Icon } from "@zerx-ui/svelte/icon";
  import { untrack } from "svelte";
  import { members, roles, teams, type Member } from "./_data";

  interface PlaygroundProps {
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

  let {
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
  }: PlaygroundProps = $props();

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

  const rowsOf = () => (subRows ? grouped : people);
  const perPage = () => (pagination ? Number(pageSize) : people.length + 1);
  const data = useUndoableRows(untrack(rowsOf), { getId: (row) => row.id });

  function editCell(rowId: string, columnId: string, value: unknown): void {
    const change = (row: Person) => ({ ...row, [columnId]: value });
    data.apply("Edited a row", (rows) => changeRows(rows, [rowId], change), `edit:${rowId}:${columnId}`);
  }
  function remove(ids: string[]): void {
    data.apply("Removed rows", (rows) => changeRows(rows, ids, () => undefined));
  }

  const columns: DataTableColumn<Person>[] = $derived.by(() => {
    const icon = (glyph: typeof circleIcon) => (headerIcons ? glyph : undefined);
    return [
      ...(reorderRows ? [rowHandleColumn<Person>()] : []),
      ...(rowSelection ? [selectColumn<Person>()] : []),
      { id: "name", header: "Name", icon: icon(circleIcon), width: 168, hideable: false, editable: editableCells },
      { id: "role", header: "Role", icon: icon(pinIcon), type: "select", options: roles, editable: editableCells },
      { id: "team", header: "Team", icon: icon(circleIcon), type: "select", options: teams, editable: editableCells },
      { id: "email", header: "Email", icon: icon(fileIcon), width: 184 },
      { id: "joined", header: "Joined", icon: icon(calendarIcon), type: "date", editable: editableCells },
      ...(textWrap
        ? [
            {
              id: "note",
              header: "Note",
              icon: icon(fileIcon),
              width: 240,
              lines: "wrap" as const,
              editable: editableCells,
            },
          ]
        : []),
      ...(rowActions
        ? [
            rowActionsColumn<Person>((row) => [
              { label: "Copy email", icon: copyIcon, onSelect: () => void navigator.clipboard.writeText(row.email) },
              { label: "Remove", icon: trashIcon, destructive: true, onSelect: () => remove([row.id]) },
            ]),
          ]
        : []),
    ];
  });

  const table = useDataTable<Person>({
    get data() {
      return data.rows;
    },
    get columns() {
      return columns;
    },
    getRowId: (row) => row.id,
    get getSubRows() {
      return subRows ? (row: Person) => row.children : undefined;
    },
    defaultPageSize: untrack(perPage),
    get pinning() {
      return stickyLeft || stickyRight;
    },
    defaultColumnPinning: untrack(() => ({
      left: stickyLeft ? ["__handle", "__select", "name"] : [],
      right: stickyRight ? ["__actions"] : [],
    })),
  });
  const views = useDataTableViews({ table });

  // 换了行结构或每页行数:换一份数据,回到第一页。
  let shape = untrack(() => `${subRows}-${pageSize}`);
  $effect(() => {
    const next = `${subRows}-${pageSize}`;
    if (next === shape) return;
    shape = next;
    untrack(() => {
      data.reset(rowsOf());
      table.clearSelection();
      table.setPageSize(perPage());
      table.setPageIndex(0);
    });
  });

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
</script>

{#snippet circleIcon()}<Icon glyph={circle} />{/snippet}
{#snippet pinIcon()}<Icon glyph={pin} />{/snippet}
{#snippet fileIcon()}<Icon glyph={file} />{/snippet}
{#snippet calendarIcon()}<Icon glyph={calendar} />{/snippet}
{#snippet copyIcon()}<Icon glyph={copy} />{/snippet}
{#snippet trashIcon()}<Icon glyph={trash} />{/snippet}
{#snippet plusIcon()}<Icon glyph={plus} />{/snippet}

<div style="display: flex; flex-direction: column; gap: 8px; inline-size: 100%">
  <div class="zx-data-table-toolbar">
    {#if title}
      <DataTableTitle {table} as="h2" {size}>Team</DataTableTitle>
    {/if}
    <div class="zx-data-table-actions">
      {#if filters}<DataTableFilters {table} {size} />{/if}
      {#if columnsMenu}<DataTableViewOptions {table} {size} />{/if}
      {#if search !== "none"}
        <DataTableSearch
          {table}
          column={search === "column" ? "name" : undefined}
          placeholder={search === "column" ? "Search names…" : "Search everything…"}
          {size}
        />
      {/if}
      {#if newItemButton}
        <Button
          variant="tertiary"
          size={size === "compact" ? "compact" : undefined}
          leadingIcon={plusIcon}
          onClick={addRow}
        >
          New item
        </Button>
      {/if}
    </div>
  </div>
  {#if savedViews}
    <DataTableViews {views} {size} />
    {#if views.dirty}
      <Button variant="ghost" style="align-self: flex-start" onClick={views.save}>Save view</Button>
    {/if}
  {/if}
  {#if filters}<DataTableFilterChips {table} {size} />{/if}
  <DataTable
    {table}
    {size}
    aria-label="Team members"
    {resizeColumns}
    {reorderColumns}
    {cellAlign}
    rowHover={rowHover === "auto" ? undefined : rowHover === "on"}
    {loading}
    onCellEdit={editableCells ? ({ rowId, columnId, value }) => editCell(rowId, columnId, value) : undefined}
    onRowReorder={reorderRows ? (move) => data.apply("Moved rows", (rows) => moveRows(rows, move)) : undefined}
    onUndo={data.undo}
    onRedo={data.redo}
  />
  {#if pagination}<DataTablePagination {table} {size} />{/if}
  {#if rowSelection}
    <DataTableSelectionBar
      {table}
      {size}
      actions={(rows) => [
        {
          value: "remove",
          label: "Remove from team",
          icon: trashIcon,
          destructive: true,
          onSelect: () => {
            remove(rows.map((row) => row.id));
            table.clearSelection();
          },
        },
      ]}
    />
  {/if}
</div>
