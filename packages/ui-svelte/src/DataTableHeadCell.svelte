<script lang="ts" generics="Row">
  import { columnLabel, cycleSort } from "@zerx-ui/core/data-table";
  import { arrowDown, arrowLeft, arrowRight, arrowUp, close, filter, sidebar } from "@zerx-ui/core/glyphs";
  import { tableHeadAttrs } from "@zerx-ui/core/table";
  import { mergeProps } from "./adapter.svelte";
  import Checkbox from "./Checkbox.svelte";
  import type { DataTablePin } from "./data-table-helpers";
  import type { DataTableColumn, DataTableState } from "./data-table-state.svelte";
  import DropdownContent from "./DropdownContent.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import Icon from "./Icon.svelte";
  import MenuItem from "./MenuItem.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    table,
    column,
    index,
    pin,
    resizable,
    movable,
    open,
    onOpenChange,
    all,
    some,
  }: {
    table: DataTableState<Row>;
    column: DataTableColumn<Row>;
    index: number;
    pin: DataTablePin | undefined;
    resizable: boolean;
    movable: boolean;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** 全选框的状态。 */
    all: boolean;
    some: boolean;
  } = $props();

  const label = $derived(columnLabel(column));
  const sort = $derived(table.sorting.find((each) => each.id === column.id));
  const direction = $derived(sort ? (sort.desc ? "desc" : "asc") : undefined);
  const sortable = $derived(!column.helper && column.sortable !== false);
  const filterable = $derived(!column.helper && column.filterable !== false && table.wiring.chipRows > 0);
  // 左右移动只在看得见、可移动的数据列之间数。
  const data = $derived(table.visibleColumns.filter((each) => !each.helper && !table.pinning.right.includes(each.id)));
  const position = $derived(data.findIndex((each) => each.id === column.id));
  const pinnable = $derived(
    table.pinningEnabled && !column.helper && column.pinnable !== false && !table.pinning.right.includes(column.id),
  );
  const hoverable = $derived(!column.helper && (movable || sortable || filterable || pinnable));
  const isLastFrozen = $derived(
    table.pinning.left.filter((id) => data.some((each) => each.id === id)).at(-1) === column.id,
  );

  function multiSort(event: MouseEvent | KeyboardEvent): void {
    if (!event.shiftKey || !sortable) return;
    event.preventDefault();
    event.stopPropagation();
    table.setSorting(cycleSort(table.sorting, column.id));
  }

  function freeze(): void {
    const visible = table.visibleColumns;
    const end = visible.findIndex((each) => each.id === column.id);
    const left = isLastFrozen
      ? visible.filter((each) => each.helper === "handle" || each.helper === "select")
      : visible.slice(0, end + 1);
    table.setColumnPinning({ left: left.map((each) => each.id), right: table.pinning.right });
  }
</script>

{#snippet up()}<Icon glyph={arrowUp} />{/snippet}
{#snippet down()}<Icon glyph={arrowDown} />{/snippet}
{#snippet cross()}<Icon glyph={close} />{/snippet}
{#snippet funnel()}<Icon glyph={filter} />{/snippet}
{#snippet backward()}<Icon glyph={arrowLeft} />{/snippet}
{#snippet forward()}<Icon glyph={arrowRight} />{/snippet}
{#snippet panel()}<Icon glyph={sidebar} />{/snippet}

{#snippet content()}
  {#if column.icon !== undefined}
    <span data-part="head-icon" aria-hidden="true">{@render column.icon?.()}</span>
  {/if}
  <span data-part="head-label">{column.header ?? label}</span>
  {#if sortable}
    <span data-part="sort" data-direction={direction} aria-hidden="true"><Icon glyph={arrowUp} /></span>
  {/if}
{/snippet}

{#if column.helper}
  <th
    {...tableHeadAttrs()}
    data-column={column.id}
    data-helper={column.helper}
    data-pinned={pin?.side}
    style:inset-inline-start={pin?.start}
    style:inset-inline-end={pin?.end}
  >
    {#if column.helper === "select"}
      <span data-part="line-box">
        <Tooltip content={`${all ? "Unselect" : "Select"} all ${table.total}`} hoverable={false}>
          {#snippet child(props)}
            <Checkbox
              {...props}
              bind:checked={() => all, () => {}}
              indeterminate={some}
              onCheckedChange={() => (all ? table.clearSelection() : table.selectAll())}
              ariaLabel="Select all rows"
            />
          {/snippet}
        </Tooltip>
      </span>
    {/if}
  </th>
{:else}
  <!-- 整格都能点。 -->
  <th
    {...tableHeadAttrs({ hoverIndex: hoverable ? index : undefined, align: column.align })}
    data-column={column.id}
    data-pinned={pin?.side}
    style:inset-inline-start={pin?.start}
    style:inset-inline-end={pin?.end}
    data-hoverable={hoverable ? "" : undefined}
    data-movable={movable ? "" : undefined}
    data-reorder-id={movable ? column.id : undefined}
    data-sorted={sort ? "" : undefined}
    data-popup-open={open ? "" : undefined}
    aria-sort={sort ? (sort.desc ? "descending" : "ascending") : undefined}
    onpointerdowncapture={(event) => {
      if (event.shiftKey && sortable) event.stopPropagation();
    }}
    onclickcapture={multiSort}
    onkeydowncapture={(event) => {
      if (event.key === "Enter") multiSort(event);
    }}
    onclick={(event) => {
      if (event.target === event.currentTarget) {
        event.currentTarget.querySelector<HTMLButtonElement>("button[data-part='head-content']")?.click();
      }
    }}
  >
    {#if hoverable}
      <DropdownMenu bind:open={() => open, (next) => onOpenChange(!!next)}>
        <DropdownTrigger>
          {#snippet child(props)}
            <button
              {...mergeProps(props, {
                type: "button",
                "data-part": "head-content",
                "aria-haspopup": "menu",
                "aria-expanded": open,
              })}
            >
              {@render content()}
            </button>
          {/snippet}
        </DropdownTrigger>
        <DropdownContent width={208} align="start" sideOffset={2}>
          {#if sortable}
            <MenuItem
              value="asc"
              label="Sort ascending"
              icon={up}
              onSelect={() => table.setSorting([{ id: column.id, desc: false }])}
            />
            <MenuItem
              value="desc"
              label="Sort descending"
              icon={down}
              onSelect={() => table.setSorting([{ id: column.id, desc: true }])}
            />
            {#if sort}
              <MenuItem
                value="clear"
                label="Clear sort"
                icon={cross}
                onSelect={() => table.setSorting(table.sorting.filter((each) => each.id !== column.id))}
              />
            {/if}
          {/if}
          {#if filterable}
            <MenuItem
              value="filter"
              label="Filter"
              icon={funnel}
              onSelect={() => {
                if (table.columnFilters.some((each) => each.id === column.id)) {
                  table.setFiltersHidden(false);
                  table.wiring.requestFilter(column.id);
                } else table.addFilter(column.id);
              }}
            />
          {/if}
          {#if movable}
            <MenuItem
              value="left"
              label="Move left"
              icon={backward}
              shortcut="alt+arrowleft"
              disabled={position <= 0}
              onSelect={() => table.moveColumn(column.id, data[position - 1]?.id ?? null)}
            />
            <MenuItem
              value="right"
              label="Move right"
              icon={forward}
              shortcut="alt+arrowright"
              disabled={position >= data.length - 1}
              onSelect={() => table.moveColumn(column.id, data[position + 2]?.id ?? null)}
            />
          {/if}
          {#if pinnable}
            <MenuItem
              value="freeze"
              label={isLastFrozen ? "Unfreeze columns" : "Freeze up to here"}
              icon={panel}
              onSelect={freeze}
            />
          {/if}
        </DropdownContent>
      </DropdownMenu>
    {:else}
      <span data-part="head-content">{@render content()}</span>
    {/if}
    {#if resizable}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_click_events_have_key_events, a11y_no_noninteractive_element_interactions -->
      <div
        data-part="resizer"
        data-column={column.id}
        role="separator"
        tabindex="0"
        aria-orientation="vertical"
        aria-label={`Resize ${label}`}
        aria-valuenow={Math.round(table.columnSizing[column.id] ?? column.width ?? 0) || undefined}
        aria-valuemin="64"
        onclick={(event) => event.stopPropagation()}
      ></div>
    {/if}
  </th>
{/if}
