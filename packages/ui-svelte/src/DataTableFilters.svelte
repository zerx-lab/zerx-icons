<script lang="ts" generics="Row">
  import { filter as filterGlyph } from "@zerx-ui/core/glyphs";
  import { mergeProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { DataTablePartProps } from "./data-table";
  import { addableColumns } from "./data-table-helpers";
  import DataTableColumnPicker from "./DataTableColumnPicker.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import Icon from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";

  let { table, size }: DataTablePartProps<Row> = $props();

  const count = $derived(table.columnFilters.length);
  const toggling = $derived(count > 0 && table.wiring.chipRows > 0);
  const hidden = $derived(table.filtersHidden);
  let open = $state(false);
</script>

{#if toggling}
  <Tooltip content={hidden ? `Show ${count} ${count === 1 ? "filter" : "filters"}` : "Hide filters"}>
    {#snippet child(props)}
      <Button
        {...mergeProps(props, { "data-zx-size": size, "aria-label": "Filters", "aria-pressed": !hidden })}
        class="zx-data-table-filter-button"
        variant="ghost"
        size="icon"
        active={!hidden}
        onClick={() => table.setFiltersHidden(!hidden)}
      >
        <Icon glyph={filterGlyph} />
        {#if hidden}<span data-part="dot"></span>{/if}
      </Button>
    {/snippet}
  </Tooltip>
{:else}
  <DropdownMenu bind:open={() => open, (next) => (open = !!next)} {size}>
    <Tooltip content="Filter" open={open ? false : undefined}>
      {#snippet child(tip)}
        <DropdownTrigger {...tip}>
          {#snippet child(props)}
            <Button
              {...mergeProps(props, { "data-zx-size": size, "aria-label": "Filter" })}
              variant="ghost"
              size="icon"
              disabled={addableColumns(table).length === 0}
            >
              <Icon glyph={filterGlyph} />
            </Button>
          {/snippet}
        </DropdownTrigger>
      {/snippet}
    </Tooltip>
    <DataTableColumnPicker {table} align="end" />
  </DropdownMenu>
{/if}
