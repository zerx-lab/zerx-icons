<script lang="ts" generics="Row">
  import { searchFieldBehavior, searchQuery } from "@zerx-ui/core/data-table";
  import { search as searchGlyph } from "@zerx-ui/core/glyphs";
  import { untrack } from "svelte";
  import { behavior } from "./adapter.svelte";
  import type { DataTableSearchProps } from "./data-table";
  import Icon from "./Icon.svelte";
  import Tooltip from "./Tooltip.svelte";

  let {
    table,
    column,
    placeholder = "Search…",
    collapsible = true,
    width = 224,
    size,
  }: DataTableSearchProps<Row> = $props();

  const query = $derived(searchQuery(table.search));
  const label = $derived(placeholder.replace(/…$/, ""));
  let expanded = $state(untrack(() => query !== ""));
  const open = $derived(!collapsible || expanded || query !== "");
  let input = $state.raw<HTMLInputElement | null>(null);
  let button = $state.raw<HTMLButtonElement | null>(null);
  const write = (next: string) => table.setSearch(column === undefined ? next : { column, query: next });
  const field = behavior(searchFieldBehavior, () => ({
    open,
    width,
    onDismiss: () => {
      write("");
      expanded = false;
      if (collapsible) requestAnimationFrame(() => button?.focus());
    },
    firstRow: () => table.wiring.element?.querySelector<HTMLElement>("tbody tr[data-row-id][tabindex]"),
  }));
</script>

<div class="zx-data-table-search" data-zx-size={size}>
  <div data-part="field" {@attach field}>
    <Icon glyph={searchGlyph} />
    <input
      bind:this={input}
      type="search"
      aria-label={label}
      {placeholder}
      value={query}
      tabindex={open ? undefined : -1}
      oninput={(event) => write(event.currentTarget.value)}
      onblur={() => {
        if (query === "") expanded = false;
      }}
    />
    {#if !open}
      <Tooltip content={label}>
        {#snippet child(props)}
          <button
            bind:this={button}
            type="button"
            aria-label={label}
            onclick={() => {
              expanded = true;
              input?.focus();
            }}
            {...props}
          ></button>
        {/snippet}
      </Tooltip>
    {/if}
  </div>
</div>
