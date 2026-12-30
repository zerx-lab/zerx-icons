<script lang="ts" generics="Row">
  import { pageSizeChoices, rowCountText } from "@zerx-ui/core/data-table";
  import { chevronLeft, chevronRight } from "@zerx-ui/core/glyphs";
  import { mergeProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { DataTablePaginationProps } from "./data-table";
  import Icon from "./Icon.svelte";
  import Select from "./Select.svelte";
  import SelectContent from "./SelectContent.svelte";
  import SelectItem from "./SelectItem.svelte";
  import SelectTrigger from "./SelectTrigger.svelte";
  import Tooltip from "./Tooltip.svelte";
  import TooltipGroup from "./TooltipGroup.svelte";

  let { table, pageSizes = [10, 20, 50], size }: DataTablePaginationProps<Row> = $props();

  const choices = $derived(pageSizeChoices(pageSizes, table.pageSize));
</script>

<div class="zx-data-table-pagination" data-zx-size={size}>
  <div data-part="count" aria-live="polite">
    {rowCountText(table.selectedTop.length, table.pageNodes.length, table.total, table.pageCount)}
  </div>
  <div data-part="controls">
    {#if choices.length > 0}
      <div data-part="group">
        <span>Rows per page</span>
        <Select
          bind:value={() => String(table.pageSize), (next) => table.setPageSize(Number(next))}
          {size}
        >
          <SelectTrigger variant="borderless" aria-label="Rows per page" />
          <SelectContent>
            {#each choices as choice (choice)}
              <SelectItem value={String(choice)} label={String(choice)} />
            {/each}
          </SelectContent>
        </Select>
      </div>
    {/if}
    <div data-part="group">
      <span>Page {table.pageIndex + 1} of {table.pageCount}</span>
      <TooltipGroup>
        <Tooltip content="Previous page">
          {#snippet child(props)}
            <Button
              {...mergeProps(props, { "data-part": "nav", "aria-label": "Previous page" })}
              variant="ghost"
              size="icon"
              disabled={table.pageIndex <= 0}
              onClick={() => table.setPageIndex(table.pageIndex - 1)}
            >
              <Icon glyph={chevronLeft} />
            </Button>
          {/snippet}
        </Tooltip>
        <Tooltip content="Next page">
          {#snippet child(props)}
            <Button
              {...mergeProps(props, { "data-part": "nav", "aria-label": "Next page" })}
              variant="ghost"
              size="icon"
              disabled={table.pageIndex >= table.pageCount - 1}
              onClick={() => table.setPageIndex(table.pageIndex + 1)}
            >
              <Icon glyph={chevronRight} />
            </Button>
          {/snippet}
        </Tooltip>
      </TooltipGroup>
    </div>
  </div>
</div>
