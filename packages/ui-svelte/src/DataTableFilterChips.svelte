<script lang="ts" generics="Row">
  import { plus } from "@zerx-ui/core/glyphs";
  import * as collapse from "@zerx-ui/core/primitives/collapse";
  import * as layout from "@zerx-ui/core/primitives/layout";
  import { spring } from "@zerx-ui/core/tokens";
  import { untrack } from "svelte";
  import { behavior, mergeProps } from "./adapter.svelte";
  import Button from "./Button.svelte";
  import type { DataTableFilterChipsProps } from "./data-table";
  import { addableColumns } from "./data-table-helpers";
  import { dataTableGutter } from "./data-table-state.svelte";
  import DataTableChip from "./DataTableChip.svelte";
  import DataTableColumnPicker from "./DataTableColumnPicker.svelte";
  import DropdownMenu from "./DropdownMenu.svelte";
  import DropdownTrigger from "./DropdownTrigger.svelte";
  import Icon from "./Icon.svelte";
  import { createExiting } from "./list.svelte";
  import { heldWhileClosed } from "./menu.svelte";
  import Tooltip from "./Tooltip.svelte";

  let { table, actions, size }: DataTableFilterChipsProps<Row> = $props();

  const CHIP_LIST = { tier: "moderate" } as const;

  $effect(() => {
    const { setChipRows } = table.wiring;
    setChipRows(1);
    return () => setChipRows(-1);
  });
  const open = $derived(table.columnFilters.length > 0 && !table.filtersHidden);
  // 退场时内容保持最后的样子。
  const filters = heldWhileClosed(
    () => table.columnFilters,
    () => open,
  );
  const list = createExiting(
    () => filters.current,
    (filter) => filter.id,
  );
  // 整行收起分两步:各项先淡出(exit-fast),之后高度再收。
  let lingering = $state(untrack(() => open));
  $effect.pre(() => {
    if (open) lingering = true;
  });
  $effect(() => {
    if (open) return;
    const timer = setTimeout(() => (lingering = false), spring.fast.exit * 1000);
    return () => clearTimeout(timer);
  });
  // 整行刚出现时在场的 chip 错开进场;首次渲染与加进已有行里的不错开。
  let wasOpen = untrack(() => open);
  let arriving = $state.raw<readonly string[]>([]);
  $effect.pre(() => {
    const next = open;
    if (next === wasOpen) return;
    wasOpen = next;
    untrack(() => (arriving = next ? filters.current.map((filter) => filter.id) : []));
  });
  const arrivalOf = (key: string) => (arriving.includes(key) ? arriving.indexOf(key) : undefined);

  const collapsing = behavior(collapse.behavior, () => ({ open: open || lingering, tier: "moderate" as const }));
  const reflowing = behavior(layout.behavior, () => CHIP_LIST);
  let adding = $state(false);
</script>

<div
  class="zx-data-table-chips"
  data-zx-size={size}
  data-part="collapse"
  data-closing={!open && lingering ? "" : undefined}
  style:--zx-dt-gutter={`${dataTableGutter(table)}px`}
  {@attach collapsing}
>
  <div data-part="collapse-content">
    <div data-part="list" class="zx-reveal-product-subtle" data-zx-layout="" {@attach reflowing}>
      {#each list.entries as entry (entry.key)}
        <DataTableChip
          {table}
          filter={entry.item}
          exiting={entry.exiting}
          arriving={arrivalOf(entry.key)}
          onExited={list.remove}
        />
      {/each}
      {#if addableColumns(table).length > 0}
        <DropdownMenu bind:open={() => adding, (next) => (adding = !!next)}>
          <Tooltip content="Add filter" open={adding ? false : undefined}>
            {#snippet child(tip)}
              <DropdownTrigger {...tip}>
                {#snippet child(props)}
                  <Button
                    {...mergeProps(props, {
                      "aria-label": "Add filter",
                      "data-arriving": arriving.length ? "" : undefined,
                      style: arriving.length ? `--zx-dt-chip-index: ${arriving.length - 1}` : undefined,
                    })}
                    variant="ghost"
                    size="icon"
                  >
                    <Icon glyph={plus} />
                  </Button>
                {/snippet}
              </DropdownTrigger>
            {/snippet}
          </Tooltip>
          <DataTableColumnPicker {table} align="start" />
        </DropdownMenu>
      {/if}
      {@render actions?.()}
    </div>
  </div>
</div>
