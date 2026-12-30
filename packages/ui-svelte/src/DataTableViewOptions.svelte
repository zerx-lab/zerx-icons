<script lang="ts" generics="Row">
  import { columnLabel, reorderBehavior, type DataTableLines } from "@zerx-ui/core/data-table";
  import { grip, sliders } from "@zerx-ui/core/glyphs";
  import { attachmentProps, behavior, mergeProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { DataTableViewOptionsProps } from "./data-table";
  import { keepFocus } from "./data-table-helpers";
  import DropdownContent from "./DropdownContent.svelte";
  import DropdownLabel from "./DropdownLabel.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownSeparator from "./DropdownSeparator.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import Icon from "./Icon.svelte";
  import MenuItem from "./MenuItem.svelte";
  import Tooltip from "./Tooltip.svelte";

  let { table, label = "Columns", size }: DataTableViewOptionsProps<Row> = $props();

  let open = $state(false);
  const data = $derived(table.columns.filter((column) => !column.helper));
  const listed = $derived(data.filter((column) => column.hideable !== false));
  const wrappable = $derived(data.filter((column) => column.lines !== undefined));
  const wrapped = $derived(wrappable.length > 0 && wrappable.every((column) => table.linesOf(column) === "wrap"));
  const reorder = attachmentProps(
    behavior(reorderBehavior, () => ({
      items: "[data-reorder-id]",
      axis: "y" as const,
      handle: ".zx-data-table-grip",
      keys: true,
      onMove: (id: string, beforeId: string | null) => keepFocus(() => table.moveColumn(id, beforeId)),
    })),
  );

  function wrap(next: boolean): void {
    const lines: Record<string, DataTableLines> = { ...table.columnLines };
    for (const column of wrappable) {
      lines[column.id] = next ? "wrap" : column.lines === "wrap" ? 1 : (column.lines as DataTableLines);
    }
    table.setColumnLines(lines);
  }
</script>

{#snippet handle()}
  <span class="zx-data-table-grip" aria-hidden="true"><Icon glyph={grip} /></span>
{/snippet}

<DropdownMenu bind:open={() => open, (next) => (open = !!next)} {size}>
  <Tooltip content={label} open={open ? false : undefined}>
    {#snippet child(tip)}
      <DropdownTrigger {...tip}>
        {#snippet child(props)}
          <Button {...mergeProps(props, { "data-zx-size": size, "aria-label": label })} variant="ghost" size="icon">
            <Icon glyph={sliders} />
          </Button>
        {/snippet}
      </DropdownTrigger>
    {/snippet}
  </Tooltip>
  <DropdownContent align="end" width={224} multiple {...reorder}>
    {#if wrappable.length > 0}
      <MenuItem
        value="__wrap"
        label="Wrap text"
        checked={wrapped}
        closeOnClick={false}
        onSelect={() => wrap(!wrapped)}
      />
      <DropdownSeparator />
    {/if}
    <DropdownLabel>{label}</DropdownLabel>
    {#each listed as column (column.id)}
      <MenuItem
        value={column.id}
        label={columnLabel(column)}
        icon={column.icon}
        checked={table.columnVisibility[column.id] !== false}
        closeOnClick={false}
        data-reorder-id={column.id}
        leading={handle}
        onSelect={() =>
          table.setColumnVisibility({
            ...table.columnVisibility,
            [column.id]: table.columnVisibility[column.id] === false,
          })}
      />
    {/each}
  </DropdownContent>
</DropdownMenu>
