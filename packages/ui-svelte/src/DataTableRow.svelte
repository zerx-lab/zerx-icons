<script lang="ts" generics="Row">
  import type { DataTableLines, DataTableNode } from "@zerx-ui/core/data-table";
  import { chevronRight, dots, grip } from "@zerx-ui/core/glyphs";
  import { tableCellAttrs } from "@zerx-ui/core/table";
  import { mergeProps, type ChildProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import Checkbox from "./Checkbox.svelte";
  import ContextMenu from "./ContextMenu.svelte";
  import ContextMenuContent from "./ContextMenuContent.svelte";
  import ContextMenuTrigger from "./ContextMenuTrigger.svelte";
  import type { DataTableProps } from "./data-table";
  import type { DataTablePin } from "./data-table-helpers";
  import type { DataTableColumn, DataTableState } from "./data-table-state.svelte";
  import DataTableCellDisplay from "./DataTableCellDisplay.svelte";
  import DataTableCellEditor from "./DataTableCellEditor.svelte";
  import DropdownContent from "./DropdownContent.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import Icon from "./Icon.svelte";
  import MenuItem from "./MenuItem.svelte";
  import TableRow from "./TableRow.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    table,
    node,
    index,
    inGroup,
    selected,
    partial,
    expanded,
    rowIndex,
    columns,
    pins,
    lines,
    firstData,
    tree,
    focusable,
    movableRows,
    editable,
    actions,
    menuOpen,
    setMenuRow,
    onCellEdit,
    hold,
    release,
  }: {
    table: DataTableState<Row>;
    node: DataTableNode<Row>;
    index: number;
    /** 下一行还是子行。 */
    inGroup: boolean;
    selected: boolean;
    partial: boolean;
    expanded: boolean;
    rowIndex: number;
    columns: DataTableColumn<Row>[];
    pins: (DataTablePin | undefined)[];
    lines: (DataTableLines | undefined)[];
    firstData: number;
    tree: boolean;
    focusable: boolean;
    movableRows: boolean;
    editable: boolean;
    actions: DataTableColumn<Row>["actions"];
    menuOpen: boolean;
    setMenuRow: (id: string | null) => void;
    onCellEdit: DataTableProps<Row>["onCellEdit"];
    hold: (cell: HTMLElement, target: Element) => void;
    release: (cell: HTMLElement) => void;
  } = $props();

  // 数据一换节点对象全部重建;单元格只跟着自己读到的值走,所以一次编辑只改它那一行。
  const id = $derived(node.id);
  const row = $derived(node.row);
  const depth = $derived(node.depth);
  const children = $derived(node.children.length);
  const expandable = $derived(children > 0);
  const selectable = $derived(columns.some((column) => column.helper === "select"));
  const guide = $derived(expanded ? "start" : depth > 0 ? (inGroup ? "line" : "end") : undefined);
  const items = $derived(actions?.(row));
  const onMenuOpen = (open: boolean) => setMenuRow(open ? id : null);
</script>

{#snippet menu()}
  {#each items ?? [] as action (action.label)}
    <MenuItem
      value={action.label}
      label={action.label}
      icon={action.icon}
      destructive={action.destructive}
      disabled={action.disabled}
      onSelect={action.onSelect}
    />
  {/each}
{/snippet}

{#snippet value(column: DataTableColumn<Row>, at: number, editing: boolean)}
  {#if editing}
    <DataTableCellEditor
      {column}
      {row}
      lines={lines[at]}
      onChange={(next) => onCellEdit?.({ rowId: id, row, columnId: column.id, value: next })}
    />
  {:else}
    <div data-part="cell-content" data-lines={lines[at]}>
      <DataTableCellDisplay {column} {row} lines={lines[at]} />
    </div>
  {/if}
{/snippet}

<!-- `editing`:可编辑的数据列。 -->
{#snippet cell(column: DataTableColumn<Row>, at: number, data: boolean, editing: boolean)}
  <td
    {...tableCellAttrs({ align: data ? column.align : undefined })}
    data-column={column.id}
    data-helper={column.helper}
    data-pinned={pins[at]?.side}
    style:inset-inline-start={pins[at]?.start}
    style:inset-inline-end={pins[at]?.end}
    data-numeric={data && (column.type === "number" || column.type === "date") ? "" : undefined}
    data-editable={editing ? "" : undefined}
    data-editor={editing ? (column.type ?? "text") : undefined}
    data-guide={tree && at === firstData ? guide : undefined}
    onfocusin={editing ? (event) => hold(event.currentTarget, event.target as Element) : undefined}
    onfocusout={editing ? (event) => release(event.currentTarget) : undefined}
  >
    {#if column.helper === "select"}
      <span data-part="line-box">
        <Tooltip content={selected ? "Unselect" : "Select"} shortcut="x" hoverable={false}>
          {#snippet child(props)}
            <Checkbox
              {...props}
              bind:checked={() => selected, () => {}}
              indeterminate={partial}
              tabindex={-1}
              ariaLabel="Select row"
            />
          {/snippet}
        </Tooltip>
      </span>
    {:else if column.helper === "handle"}
      {#if movableRows && depth === 0}
        <Tooltip content="Drag to move" shortcut="alt+arrowup+arrowdown" hoverable={false}>
          {#snippet child(props)}
            <button
              {...props}
              type="button"
              data-part="handle"
              tabindex="-1"
              aria-label="Drag to move row"
              aria-keyshortcuts="Alt+ArrowUp Alt+ArrowDown"
            >
              <Icon glyph={grip} />
            </button>
          {/snippet}
        </Tooltip>
      {/if}
    {:else if column.helper === "actions"}
      <span data-part="line-box">
        <DropdownMenu onOpenChange={onMenuOpen}>
          <DropdownTrigger>
            {#snippet child(props)}
              <Button
                variant="ghost"
                size="icon"
                {...mergeProps(props, { "data-part": "row-actions", "aria-label": column.label ?? "Row actions" })}
              >
                <Icon glyph={dots} />
              </Button>
            {/snippet}
          </DropdownTrigger>
          <DropdownContent width={224} align="end">{@render menu()}</DropdownContent>
        </DropdownMenu>
      </span>
    {:else if tree && at === firstData}
      <div data-part="tree">
        <span data-part="expander-slot">
          {#if expandable}
            <Tooltip content={`${expanded ? "Collapse" : "Expand"} ${children}`} hoverable={false}>
              {#snippet child(props)}
                <button
                  type="button"
                  data-part="expander"
                  tabindex="-1"
                  aria-expanded={expanded}
                  aria-label={`${expanded ? "Collapse" : "Expand"} ${children} ${children === 1 ? "sub-row" : "sub-rows"}`}
                  {...mergeProps(props, { onclick: () => table.setExpanded(id, !expanded) })}
                >
                  <Icon glyph={chevronRight} />
                </button>
              {/snippet}
            </Tooltip>
          {/if}
        </span>
        {@render value(column, at, editing)}
      </div>
    {:else}
      {@render value(column, at, editing)}
    {/if}
  </td>
{/snippet}

{#snippet element(props?: ChildProps)}
  <TableRow
    {...props}
    {index}
    data-row-id={id}
    data-depth={depth}
    data-parent-id={node.parentId}
    data-selectable={selectable ? "" : undefined}
    data-expandable={expandable ? "" : undefined}
    data-expanded={expanded ? "" : undefined}
    data-menu-open={menuOpen ? "" : undefined}
    data-group-inner={inGroup ? "" : undefined}
    aria-selected={focusable && selectable ? selected : undefined}
    aria-level={tree && focusable ? depth + 1 : undefined}
    aria-expanded={focusable && expandable ? expanded : undefined}
    aria-posinset={tree && focusable ? node.position : undefined}
    aria-setsize={tree && focusable ? node.siblings : undefined}
    aria-rowindex={focusable ? rowIndex : undefined}
  >
    {#each columns as column, at (column.id)}
      {@render cell(column, at, !column.helper, !column.helper && column.editable === true && editable)}
    {/each}
  </TableRow>
{/snippet}

{#if items}
  <ContextMenu onOpenChange={onMenuOpen}>
    <ContextMenuTrigger>
      {#snippet child(props)}
        {@render element(props)}
      {/snippet}
    </ContextMenuTrigger>
    <ContextMenuContent width={224}>{@render menu()}</ContextMenuContent>
  </ContextMenu>
{:else}
  {@render element()}
{/if}
