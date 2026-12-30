<!-- 单元格静止时的内容。 -->
<script lang="ts" generics="Row">
  import {
    columnOptions,
    columnValue,
    isEmptyValue,
    valueText,
    type DataTableLines,
    type DataTableOption,
  } from "@zerx-ui/core/data-table";
  import type { BadgeColor } from "./badge";
  import Badge from "./Badge.svelte";
  import { formatDateValue, linkHref } from "./data-table-helpers";
  import type { DataTableColumn } from "./data-table-state.svelte";

  let { column, row, lines }: { column: DataTableColumn<Row>; row: Row; lines: DataTableLines | undefined } = $props();

  const value = $derived(columnValue(column, row));
  const options = $derived(column.type === "tags" || column.type === "select" ? columnOptions(column) : []);
  const option = $derived(column.type === "select" ? options.find((each) => each.value === String(value)) : undefined);
  const href = $derived(column.type === "link" ? linkHref(column, String(value)) : "");
  const external = $derived(/^https?:/i.test(href));
</script>

{#snippet tag(found: DataTableOption | undefined, item: unknown)}
  <Badge color={(found?.color ?? "gray") as BadgeColor}>{found?.label ?? String(item)}</Badge>
{/snippet}

{#if column.cell}
  {@render column.cell(row, value)}
{:else if column.type === "tags"}
  {#if Array.isArray(value)}
    <span data-part="tags" data-lines={lines}>
      {#each value as item, index (index)}
        {@render tag(
          options.find((each) => each.value === String(item)),
          item,
        )}
      {/each}
    </span>
  {/if}
{:else if isEmptyValue(value)}
  <!-- 空值什么都不画。 -->
{:else if column.type === "select"}
  {#if option?.color}
    <Badge variant="ghost" color={option.color as BadgeColor}>{option.label}</Badge>
  {:else}
    {option?.label ?? String(value)}
  {/if}
{:else if column.type === "date" || value instanceof Date}
  {formatDateValue(value) || valueText(value)}
{:else if column.type === "link"}
  <a data-part="link" {href} target={external ? "_blank" : undefined} rel={external ? "noreferrer" : undefined}>
    {String(value)}
  </a>
{:else}
  {valueText(value)}
{/if}
